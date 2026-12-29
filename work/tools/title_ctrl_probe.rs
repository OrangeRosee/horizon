// Fork-only: real key presses on the world search of the title menu while the game loads, handled as
// `menu_event` does (the held keys first, then `title_key`).
#[cfg(test)]
mod x11_proof {
    use super::*;
    use horizon_core::nbt::Tag;
    use winit::{
        application::ApplicationHandler,
        event_loop::{ActiveEventLoop, EventLoop},
        platform::x11::EventLoopBuilderExtX11,
        window::{Window, WindowId},
    };
    struct App {
        window: Option<Window>,
        menu: StartupMenu,
        seen: Vec<String>,
    }
    impl ApplicationHandler for App {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            let attr = Window::default_attributes().with_title("CtrlKeys");
            self.window = Some(el.create_window(attr).unwrap());
        }
        fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            let event = match event {
                WindowEvent::ModifiersChanged(mods) => {
                    self.menu.modifiers = mods.state();
                    return;
                }
                WindowEvent::KeyboardInput {
                    event,
                    is_synthetic: false,
                    ..
                } => event,
                _ => return,
            };
            let PhysicalKey::Code(key) = event.physical_key else {
                return;
            };
            if event.state != ElementState::Pressed {
                self.menu.physical_keys.remove(&key);
                return;
            }
            self.menu.physical_keys.insert(key);
            if matches!(key, KeyCode::ControlLeft | KeyCode::ControlRight) {
                return;
            }
            if key == KeyCode::F8 {
                println!("RESULT world search [{}]", self.seen.join(" "));
                el.exit();
                return;
            }
            self.menu.title_key(&event, (480.0, 262.0));
            self.seen.push(format!(
                "{}{key:?}(text {:?})={:?}",
                if self.menu.has_control_down_with_quirk() { "Ctrl+" } else { "" },
                event.text.as_deref(),
                self.menu.title.as_ref().unwrap().search_text(),
            ));
        }
    }

    #[test]
    fn x11_ctrl_keys() {
        let root = std::env::temp_dir().join(format!("horizon-ctrl-proof-{}", std::process::id()));
        let saves = root.join("saves");
        std::fs::create_dir_all(saves.join("World")).unwrap();
        crate::save::write_dat(
            &saves.join("World").join("level.dat"),
            Tag::compound([(
                "Data",
                Tag::compound([
                    ("LevelName", Tag::String("World".into())),
                    ("DataVersion", Tag::Int(horizon_world::DATA_VERSION)),
                    ("GameType", Tag::Int(1)),
                ]),
            )]),
        )
        .unwrap();
        let mut title = Title::new(saves, &root, "");
        title.enter_singleplayer();
        title.click(240.0, 30.0, (480.0, 262.0));
        assert!(title.has_caret_field(), "the search has the focus");
        let mut app = App {
            window: None,
            menu: StartupMenu {
                title: Some(title),
                ..Default::default()
            },
            seen: Vec::new(),
        };
        let mut builder = EventLoop::builder();
        builder.with_any_thread(true);
        builder.build().unwrap().run_app(&mut app).unwrap();
        assert!(!app.seen.is_empty());
    }
}
