use super::*;
use crate::app::{COUNT, Web};
use skyward_net::browser::Item;
pub(super) fn browser(cx: &Ctx) -> Frame {
    let (t, f, s) = (cx.t, cx.f, cx.state);
    let b = &s.browser;
    let mut c = page(cx);
    let top = t.m.content_top;
    let mut y = top;
    let mut out = vec![];
    let title = "网页浏览";
    macro_rules! button {
        ($label:expr,$cmd:expr) => {{
            let row = widgets::list(
                &mut c,
                t,
                f,
                y,
                &[Row::new($label).icon(BLUE, Icon::Layers)],
            );
            out.extend(hits(&row.rows, &[Action::Web($cmd)]));
            row.bottom
        }};
    }
    if b.editing {
        let field = widgets::text_field(&mut c, t, f, y, &b.address, false);
        out.push(Hit {
            rect: field.text.rect,
            action: Action::Caret,
        });
        let row = widgets::list(
            &mut c,
            t,
            f,
            field.bottom,
            &[Row::new("清空网址"), Row::new("取消输入")],
        );
        out.extend(hits(
            &row.rows,
            &[Action::Web(Web::Clear), Action::Web(Web::Cancel)],
        ));
        keyboard_hits(&mut c, t, f, s, "打开", &mut out);
        return Frame {
            caret: Some(field.caret),
            fields: vec![(Action::Caret, field.text)],
            ..Frame::new(t, c, out, title, top)
        };
    }
    if !b.message.is_empty() {
        y = widgets::paragraph(&mut c, t, f, y, &b.message)
    }
    if b.busy {
        if let Some(file) = &b.offer {
            y = widgets::footnote(&mut c, t, f, y, &file.name)
        }
        button!("取消请求", Web::Cancel);
    } else if let Some(file) = &b.offer {
        let size = file
            .bytes
            .map_or_else(|| "大小未知".into(), |n| format!("{} B", n));
        y = widgets::paragraph(&mut c, t, f, y, &format!("{} · {}", file.name, size));
        let source = file
            .url
            .split('?')
            .next()
            .unwrap_or("")
            .chars()
            .take(320)
            .collect::<String>();
        y = widgets::footnote(&mut c, t, f, y, &source);
        y = widgets::footnote(
            &mut c,
            t,
            f,
            y,
            "请核对来源。仅保存文件，不校验签名，不会自动刷写。",
        );
        y = button!("保存到 /sdcard/Download", Web::Save);
        button!("取消", Web::Cancel);
    } else {
        y = button!("输入网址 · HTTPS", Web::Edit);
        if b.url.is_empty() {
            y = button!("Skyward · DBY-W09 发布页", Web::Home);
            widgets::footnote(
                &mut c,
                t,
                f,
                y,
                "先连接 WLAN。可阅读静态网页和打开链接，不运行脚本。下载 ZIP、IMG 等文件前请先在「解密」打开内部存储。",
            );
        } else {
            if !b.history.is_empty() {
                y = button!("返回上一个网页", Web::Back)
            }
            let info = format!(
                "{}  ·  {}/{}",
                b.url
                    .split('?')
                    .next()
                    .unwrap_or("")
                    .chars()
                    .take(150)
                    .collect::<String>(),
                b.start / COUNT + 1,
                b.items.len().div_ceil(COUNT).max(1)
            );
            y = widgets::footnote(&mut c, t, f, y, &info);
            if b.start > 0 {
                y = button!("上一页", Web::Prev)
            }
            for (i, item) in b.items.iter().enumerate().skip(b.start).take(COUNT) {
                y = match item {
                    Item::Text(text) => widgets::paragraph(&mut c, t, f, y, text),
                    Item::Link(label, url) => {
                        let host = url
                            .trim_start_matches("https://")
                            .split('/')
                            .next()
                            .unwrap_or("");
                        let caption = label.chars().take(100).collect::<String>();
                        let row =
                            widgets::list(&mut c, t, f, y, &[Row::new(&caption).subtitle(host)]);
                        out.extend(hits(&row.rows, &[Action::Web(Web::Link(i))]));
                        row.bottom
                    }
                }
            }
            if b.start + COUNT < b.items.len() {
                button!("下一页", Web::Next);
            }
        }
    }
    Frame::new(t, c, out, title, top)
}
