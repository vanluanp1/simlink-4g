use super::*;
use crate::{adb::Phone, net::Adapter};
use std::sync::{atomic::AtomicBool, mpsc, Arc};

fn frame(ctx: &Context, app: &mut App, events: Vec<Event>) {
    let input = RawInput {
        screen_rect: Some(rect(0., 0., 1024., 722.)),
        events,
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| {
        app.header(ctx);
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(26, 19)),
            )
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt(app.tab)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if app.tab == 0 {
                            app.dashboard(ui)
                        } else if app.tab == 1 {
                            app.device(ui)
                        } else if app.tab == 3 {
                            app.settings(ui)
                        } else if app.tab == 4 {
                            app.logs(ui)
                        }
                    });
            });
    });
}
fn click(ctx: &Context, app: &mut App, x: f32, y: f32) {
    let pos = pos2(x, y);
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
}
#[test]
fn buttons_dispatch_only_when_connected() {
    let ctx = Context::default();
    configure(&ctx);
    let (send, rx) = mpsc::channel();
    let client = Client {
        send,
        recv: mpsc::channel().1,
        cancel: Arc::new(AtomicBool::new(false)),
        join: None,
    };
    let mut a = App {
        client,
        v: View::default(),
        edit: Settings::default(),
        dir: PathBuf::new(),
        tab: 0,
        started: Instant::now(),
        toast: None,
        confirm: None,
        waiting: false,
        first: false,
        capture: None,
        shot: false,
        search: String::new(),
    };
    frame(&ctx, &mut a, vec![]);
    click(&ctx, &mut a, 100., 290.);
    assert!(rx.try_recv().is_err());
    a.tab = 4;
    frame(&ctx, &mut a, vec![]);
    click(&ctx, &mut a, 889., 183.);
    assert!(matches!(rx.try_recv(), Ok(Action::Report)));
    a.waiting = false;
    a.tab = 1;
    a.v.agent = true;
    a.v.paired = true;
    frame(&ctx, &mut a, vec![]);
    click(&ctx, &mut a, 888., 184.);
    assert!(a.confirm == Some(Confirm::Adb));
    assert!(rx.try_recv().is_err());
    a.confirm = None;
    a.v.agent = false;
    frame(&ctx, &mut a, vec![]);
    click(&ctx, &mut a, 888., 184.);
    assert!(matches!(rx.try_recv(), Ok(Action::UseAgent(true))));
    a.waiting = false;
    a.v.paired = false;
    a.tab = 0;
    a.v.card = Some(Adapter::default());
    a.v.phone = Some(Phone {
        source: "rmnet_data0".into(),
        data: true,
        tether: true,
        ..Default::default()
    });
    frame(&ctx, &mut a, vec![]);
    click(&ctx, &mut a, 100., 290.);
    assert!(matches!(rx.try_recv(), Ok(Action::Check)));
    a.waiting = false;
    frame(&ctx, &mut a, vec![]);
    click(&ctx, &mut a, 255., 290.);
    assert!(a.confirm == Some(Confirm::Air));
    assert!(rx.try_recv().is_err());
    a.confirm = None;
    click(&ctx, &mut a, 541., 35.);
    assert_eq!(a.tab, 3);
    frame(&ctx, &mut a, vec![]);
    click(&ctx, &mut a, 271., 218.);
    assert!(!a.edit.air);
    click(&ctx, &mut a, 920., 111.);
    assert!(matches!(rx.try_recv(),Ok(Action::Save(s)) if !s.air));
}
