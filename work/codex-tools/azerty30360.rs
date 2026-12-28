// Fork-only. Included under chat::tests to reuse the real chat and its asset-free font.
#[test]
fn x11_chat_layout() {
    use crate::clipboard::{SystemClipboard, edit_shortcut, shortcut_letter};
    use winit::{
        application::ApplicationHandler,
        event::{ElementState, WindowEvent},
        event_loop::{ActiveEventLoop, EventLoop},
        keyboard::PhysicalKey,
        platform::x11::EventLoopBuilderExtX11,
        window::{Window, WindowId},
    };

    #[derive(Default)]
    struct App {
        window: Option<Window>,
        ctrl: bool,
        count: usize,
    }
    impl ApplicationHandler for App {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            let attr = Window::default_attributes().with_title("Chat30360");
            self.window = Some(el.create_window(attr).unwrap());
        }
        fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            let event = match event {
                WindowEvent::ModifiersChanged(mods) => {
                    self.ctrl = mods.state().control_key();
                    return;
                }
                WindowEvent::KeyboardInput {
                    event,
                    is_synthetic: false,
                    ..
                } if event.state == ElementState::Pressed && !event.repeat => event,
                _ => return,
            };
            let PhysicalKey::Code(key @ (K::KeyA | K::KeyQ | K::ArrowLeft)) = event.physical_key
            else {
                return;
            };
            assert!(self.ctrl);
            let layout = std::env::var("CHAT_LAYOUT").unwrap();
            let letter = shortcut_letter(&event.logical_key, event.physical_key);
            let shortcut = edit_shortcut(letter, self.ctrl, false, false);
            let font = font();
            let m = Measure(&font);
            let registries = Registries::default();
            let c = game_commands(&registries);
            let history = VecDeque::new();
            let type_after = |fixed: bool| {
                let mut s = ChatScreen::new(&m, &c, "", false, 0, 640, 360, full());
                s.type_text(&m, &c, "abc");
                if let Some(action) = shortcut {
                    s.shortcut(&m, &c, action, &mut SystemClipboard::default());
                } else if fixed {
                    s.key_after_shortcut(&m, &c, &history, key, false, self.ctrl);
                } else {
                    s.key(&m, &c, &history, key, false, self.ctrl);
                }
                s.type_text(&m, &c, "x");
                s.input.value.clone()
            };
            let old = type_after(false);
            let new = type_after(true);
            println!(
                "layout={layout} ctrl+{key:?} logical={:?} before={old} after={new}",
                event.logical_key
            );
            let expected = match (layout.as_str(), key) {
                ("fr", K::KeyA) => ("x", "abcx"),
                ("fr", K::KeyQ) | ("us" | "ru", K::KeyA) => ("x", "x"),
                ("us" | "ru", K::KeyQ) => ("abcx", "abcx"),
                (_, K::ArrowLeft) => ("xabc", "xabc"),
                _ => unreachable!(),
            };
            assert_eq!((old.as_str(), new.as_str()), expected);
            assert_eq!(key, [K::KeyA, K::KeyQ, K::ArrowLeft][self.count]);
            self.count += 1;
            if self.count == 3 {
                el.exit();
            }
        }
    }
    let mut app = App::default();
    let mut builder = EventLoop::builder();
    builder.with_any_thread(true);
    builder.build().unwrap().run_app(&mut app).unwrap();
    assert_eq!(app.count, 3);
}
