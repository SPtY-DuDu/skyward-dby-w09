use super::*;
use skyward_net::{
    browser::{FileOffer, Item, Output, Progress, request},
    http::Servers,
};
use std::sync::{
    Arc,
    atomic::Ordering::Relaxed,
    mpsc::{self, Receiver, TryRecvError},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Web {
    Edit,
    Clear,
    Go,
    Link(usize),
    Back,
    Next,
    Prev,
    Save,
    Cancel,
    Home,
}

pub const COUNT: usize = 10;
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Browser {
    pub address: Line,
    pub editing: bool,
    pub url: String,
    pub items: Vec<Item>,
    pub start: usize,
    pub message: String,
    pub offer: Option<FileOffer>,
    pub busy: bool,
    pub history: Vec<(String, usize)>,
}
#[derive(Default)]
pub(super) struct WebWorker {
    pub servers: Servers,
    job: Option<(Arc<Progress>, Receiver<Result<Output, String>>)>,
    previous: Option<(String, usize)>,
    restore: Option<usize>,
}
impl App {
    pub fn web_dns(&mut self, servers: Servers) {
        self.web.servers = servers
    }
    pub fn web_busy(&self) -> bool {
        self.web.job.is_some()
    }
    pub(super) fn browse(&mut self, cmd: Web) {
        if self.screen() != Screen::Browser {
            return;
        }
        self.top_mut().1 = 0.;
        self.refresh();
        let b = &mut self.state.browser;
        if let Some((p, _)) = &self.web.job {
            if cmd == Web::Cancel {
                p.cancel.store(true, Relaxed);
                b.message = "正在取消…".into()
            }
            return;
        }
        let mut save = None;
        self.web.restore = None;
        let url = match cmd {
            Web::Cancel => {
                b.offer = None;
                b.editing = false;
                b.message.clear();
                return;
            }
            Web::Edit => {
                b.editing = true;
                b.message.clear();
                self.state.layer = Layer::Letters;
                return;
            }
            Web::Clear => {
                b.address.clear();
                return;
            }
            Web::Go => b.address.to_string(),
            Web::Home => "https://github.com/SPtY-DuDu/skyward-dby-w09/releases/latest".into(),
            Web::Link(i) => {
                let Some(Item::Link(_, url)) = b.items.get(i) else {
                    return;
                };
                url.clone()
            }
            Web::Next => {
                if b.start + COUNT < b.items.len() {
                    b.start += COUNT
                }
                return;
            }
            Web::Prev => {
                b.start = b.start.saturating_sub(COUNT);
                return;
            }
            Web::Back => {
                let Some((url, i)) = b.history.last() else {
                    return;
                };
                self.web.restore = Some(*i);
                url.clone()
            }
            Web::Save => {
                let Some(offer) = b.offer.clone() else { return };
                let url = offer.url.clone();
                save = Some(offer);
                url
            }
        };
        if url.trim().is_empty() {
            return;
        }
        self.web.previous = (!b.url.is_empty() && self.web.restore.is_none() && b.url != url)
            .then(|| (b.url.clone(), b.start));
        let servers = self.web.servers.clone();
        let p = Arc::new(Progress::default());
        let sender = p.clone();
        let (tx, rx) = mpsc::channel();
        if std::thread::Builder::new()
            .name("web".into())
            .spawn(move || {
                let _ = tx.send(
                    request(servers, &url, save, &sender)
                        .map_err(|e| e.to_string().chars().take(180).collect()),
                );
            })
            .is_err()
        {
            b.message = "无法启动浏览器线程".into();
            return;
        }
        self.web.job = Some((p, rx));
        b.editing = false;
        b.busy = true;
        b.message = "正在连接…".into();
    }
    pub fn poll_web(&mut self) {
        let Some((p, rx)) = &self.web.job else { return };
        let visible = self.screen() == Screen::Browser;
        if !visible {
            p.cancel.store(true, Relaxed)
        }
        let b = &mut self.state.browser;
        let result = match rx.try_recv() {
            Err(TryRecvError::Empty) => {
                let n = p.bytes.load(Relaxed);
                if n > 0 && !p.cancel.load(Relaxed) {
                    let msg = format!("正在下载 · {} MiB", n >> 20);
                    if b.message != msg {
                        b.message = msg;
                        if visible {
                            self.refresh()
                        }
                    }
                }
                return;
            }
            Err(_) => Err("请求中断".into()),
            Ok(v) => v,
        };
        b.busy = false;
        b.offer = None;
        b.message.clear();
        match result {
            Ok(Output::Saved(s)) => b.message = s,
            _ if p.cancel.load(Relaxed) => b.message = "已取消".into(),
            Err(e) => b.message = e,
            Ok(Output::Offer(f)) => b.offer = Some(f),
            Ok(Output::Page(url, items)) => {
                if let Some(entry) = self.web.previous.take() {
                    if b.history.len() >= 16 {
                        b.history.remove(0);
                    }
                    b.history.push(entry)
                }
                b.start = 0;
                if let Some(i) = self.web.restore.take() {
                    b.history.pop();
                    if i < items.len() {
                        b.start = i
                    }
                }
                b.address = url.as_str().into();
                b.url = url;
                b.items = items;
                if b.items.is_empty() {
                    b.message = "没有可读文字或链接，网页可能需要 JavaScript".into()
                }
            }
        }
        self.web.job = None;
        if visible {
            self.top_mut().1 = 0.;
            self.refresh()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::*;
    #[test]
    fn browser_controls() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Advanced, W, H, PPD);
        tap(&mut app, &f, &i, Action::Open(Screen::Browser));
        assert_eq!(app.screen(), Screen::Browser);
        tap(&mut app, &f, &i, Action::Web(Web::Edit));
        assert!(app.state.browser.editing);
        tap(&mut app, &f, &i, Action::Type(Cap::Char('a')));
        assert_eq!(app.state.browser.address.as_str(), "a");
        tap(&mut app, &f, &i, Action::Web(Web::Clear));
        assert!(app.state.browser.address.is_empty());
        tap(&mut app, &f, &i, Action::Web(Web::Cancel));
        assert!(!app.state.browser.editing);
        app.state.browser.url = "https://example.org".into();
        app.state.browser.items = vec![Item::Text("test".into()); COUNT + 1];
        app.browse(Web::Next);
        assert_eq!(app.state.browser.start, COUNT);
        tap(&mut app, &f, &i, Action::Web(Web::Prev));
        assert_eq!(app.state.browser.start, 0);
        app.state.browser.offer = Some(FileOffer {
            name: "test.zip".into(),
            url: "https://example.org/test.zip".into(),
            bytes: Some(5),
        });
        app.refresh();
        tap(&mut app, &f, &i, Action::Web(Web::Cancel));
        assert!(app.state.browser.offer.is_none() && !app.web_busy());
    }
}
