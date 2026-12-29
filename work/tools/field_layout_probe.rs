// Fork-only. Included under chat::tests to reuse the asset-free font: what each text field holds after Ctrl and a real
// key, with the calls the screens make (the shortcut by letter first, then the key, then the typed text).
#[test]
fn x11_field_layout() {
    use crate::clipboard::{MemoryClipboard, edit_shortcut, shortcut_letter};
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
            let attr = Window::default_attributes().with_title("FieldLayout");
            self.window = Some(el.create_window(attr).unwrap());
        }
        fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            let event = match event {
                WindowEvent::ModifiersChanged(mods) => {
                    self.ctrl = mods.state().control_key();
                    return;
                }
                WindowEvent::KeyboardInput { event, is_synthetic: false, .. }
                    if event.state == ElementState::Pressed && !event.repeat => event,
                _ => return,
            };
            let PhysicalKey::Code(key @ (K::KeyA | K::KeyQ | K::ArrowLeft)) = event.physical_key
            else {
                return;
            };
            assert!(self.ctrl);
            let letter = shortcut_letter(&event.logical_key, event.physical_key);
            let shortcut = edit_shortcut(letter, self.ctrl, false, false);
            let mut board = MemoryClipboard::default();

            let mut edit = crate::ui::EditBox::new(0.0, 0.0, 200.0, 20.0);
            edit.set_value("abc");
            match shortcut {
                Some(shortcut) => _ = edit.shortcut(shortcut, &mut board),
                None => _ = edit.key(key, self.ctrl, false),
            }
            edit.insert_text("x");

            let font = font();
            let m = Measure(&font);
            let registries = Registries::default();
            let c = game_commands(&registries);
            let mut command = ChatScreen::command_block(&m, &c, "abc", 640, 360);
            match shortcut {
                Some(shortcut) => command.shortcut(&m, &c, shortcut, &mut board),
                None => _ = command.field_key(&m, &c, key, false, self.ctrl),
            }
            command.type_text(&m, &c, "x");
            println!(
                "RESULT {} {key:?} {:?} EditBox={} command={}",
                std::env::var("FIELD_LAYOUT").unwrap(),
                event.logical_key, edit.value, command.input.value
            );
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
