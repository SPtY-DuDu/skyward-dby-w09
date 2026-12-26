#![allow(dead_code)]
#[path = "../crates/skyward/src/dby_touch.rs"]
mod dby_touch;
mod app {
    #[derive(Debug,PartialEq,Clone,Copy)]
    pub enum Touch { Down(u32,f32,f32), Move(u32,f32,f32), Up(u32) }
}
#[path = "../crates/skyward-ui/src/slots.rs"]
mod slots;
#[test]
fn dby_slot_events() {
    let mut f = dby_touch::Frame::default();
    let mut slots = slots::Slots::new(10);
    let mut send = |frame: &mut dby_touch::Frame, dropped: bool| {
        for (i, point) in frame.report(dropped).into_iter().enumerate() {
            slots.select(i);
            if let Some((x,y)) = point {
                slots.contact(i as i32);
                if slots.at(i)!=(x,y) { slots.x(x); slots.y(y); }
            } else { slots.contact(-1); }
        }
        slots.report(|x,y| (x as f32/12799.0*1600.0,y as f32/20479.0*2560.0))
    };
    f.id(7); f.x(0); f.y(0);
    assert_eq!(send(&mut f,false), [app::Touch::Down(7,0.,0.)]);
    f.id(7); f.x(0); f.y(0);
    assert!(send(&mut f,false).is_empty());
    f.id(7); f.x(12799); f.y(20479);
    assert_eq!(send(&mut f,false), [app::Touch::Move(7,1600.,2560.)]);
    assert_eq!(send(&mut f,true), [app::Touch::Up(7)]);
}
