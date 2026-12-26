//! Direct protocol A support for DBY input_mt_wrapper. No virtual devices.
#[derive(Default)]
pub(super) struct Frame {
    x: Option<i32>,
    y: Option<i32>,
    id: Option<i32>,
    points: [Option<(i32, i32)>; 10],
    invalid: bool,
    released: bool,
}

impl Frame {
    pub(super) fn x(&mut self, v: i32) { self.x = Some(v); }
    pub(super) fn y(&mut self, v: i32) { self.y = Some(v); }
    pub(super) fn id(&mut self, v: i32) { self.id = Some(v); }
    pub(super) fn touch(&mut self, v: i32) { self.released = v == 0; }

    pub(super) fn contact(&mut self) {
        match (self.id.take(), self.x.take(), self.y.take()) {
            (None | Some(-1), None, None) => {}
            (Some(id @ 0..=9), Some(x @ 0..=12799), Some(y @ 0..=20479)) => {
                if self.points[id as usize].replace((x, y)).is_some() {
                    self.invalid = true;
                }
            }
            _ => self.invalid = true,
        }
    }

    pub(super) fn report(&mut self, dropped: bool) -> [Option<(i32, i32)>; 10] {
        self.contact();
        let frame = std::mem::take(self);
        if dropped || frame.invalid || frame.released { [None; 10] } else { frame.points }
    }
}

#[cfg(test)]
mod tests {
    use super::Frame;
    fn point(f: &mut Frame, id: i32, x: i32, y: i32) {
        f.id(id); f.x(x); f.y(y); f.contact();
    }
    #[test]
    fn two_contacts_reordered_then_lifted() {
        let mut f = Frame::default();
        f.touch(1);
        point(&mut f, 9, 12799, 20479);
        point(&mut f, 0, 0, 0);
        let a = f.report(false);
        assert_eq!(a[0], Some((0,0)));
        assert_eq!(a[9], Some((12799,20479)));
        point(&mut f, 0, 1, 2);
        point(&mut f, 9, 33, 44);
        let b = f.report(false);
        assert_eq!(b[9], Some((33,44)));
        point(&mut f, 0, 2, 3);
        assert_eq!(f.report(false)[9], None);
        f.touch(0);
        assert_eq!(f.report(false), [None;10]);
    }
    #[test]
    fn incomplete_duplicate_or_out_of_range() {
        let mut f = Frame::default();
        for (id,x,y) in [(10,0,0),(-1,0,0),(1,12800,0),(0,0,20480),(0,-1,0)] {
            point(&mut f,id,x,y);
            assert_eq!(f.report(false),[None;10]);
        }
        f.id(1); f.x(20);
        assert_eq!(f.report(false),[None;10]);
        point(&mut f,1,2,3); point(&mut f,1,4,5);
        assert_eq!(f.report(false),[None;10]);
    }
    #[test]
    fn drop_then_resume_without_final_mt_separator() {
        let mut f = Frame::default();
        point(&mut f,2,32,54);
        assert_eq!(f.report(true),[None;10]);
        f.x(20); f.id(2); f.y(30);
        assert_eq!(f.report(false)[2],Some((20,30)));
        point(&mut f,2,1,2); f.touch(0);
        assert_eq!(f.report(false),[None;10]);
    }
}
