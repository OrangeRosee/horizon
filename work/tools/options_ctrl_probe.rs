// Fork-only: real key presses in the Options searches, handled as the window's Options arm does.
#[cfg(test)]
mod x11_proof {
    use super::*;
    use winit::{
        application::ApplicationHandler,
        event::{ElementState, WindowEvent},
        event_loop::{ActiveEventLoop, EventLoop},
        keyboard::{KeyCode as K, PhysicalKey},
        platform::x11::EventLoopBuilderExtX11,
        window::{Window, WindowId},
    };
    const PAGES: [Page; 2] = [Page::Language, Page::KeyBinds];
    struct App {
        window: Option<Window>,
        atlas: HudAtlas,
        s: Settings,
        ui: OptionsUi,
        mods: winit::keyboard::ModifiersState,
        page: usize,
        seen: Vec<String>,
    }
    impl App {
        fn open(&mut self) {
            self.ui = OptionsUi::default();
            self.ui.show(PAGES[self.page]);
            self.ui.settings_search.focused = self.page == 1;
            assert!(self.ui.typing(), "the search has the focus");
        }
        fn value(&self) -> &str {
            if self.page == 0 {
                &self.ui.language_search.value
            } else {
                &self.ui.settings_search.value
            }
        }
    }
    impl ApplicationHandler for App {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            let attr = Window::default_attributes().with_title("CtrlKeys");
            self.window = Some(el.create_window(attr).unwrap());
            self.open();
        }
        fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            let event = match event {
                WindowEvent::ModifiersChanged(mods) => {
                    self.mods = mods.state();
                    return;
                }
                WindowEvent::KeyboardInput {
                    event,
                    is_synthetic: false,
                    ..
                } if event.state == ElementState::Pressed && !event.repeat => event,
                _ => return,
            };
            let PhysicalKey::Code(key) = event.physical_key else {
                return;
            };
            if matches!(key, K::ControlLeft | K::ControlRight) {
                return;
            }
            if key == K::F8 {
                println!("RESULT {:?} [{}]", PAGES[self.page], self.seen.join(" "));
                self.seen.clear();
                self.page += 1;
                if self.page == PAGES.len() {
                    el.exit();
                } else {
                    self.open();
                }
                return;
            }
            let ctrl = self.mods.control_key();
            self.ui.modifiers = u32::from(ctrl) * 2;
            let (text, shift) = (event.text.as_deref(), self.mods.shift_key());
            self.ui.key_modifiers(&mut self.s, &self.atlas, key, text, shift);
            self.seen.push(format!(
                "{}{key:?}={:?}",
                if ctrl { "Ctrl+" } else { "" },
                self.value()
            ));
        }
    }

    #[test]
    fn x11_ctrl_keys() {
        let mut app = App {
            window: None,
            atlas: crate::hud::test_atlas(),
            s: Settings::default(),
            ui: OptionsUi::default(),
            mods: Default::default(),
            page: 0,
            seen: Vec::new(),
        };
        let mut builder = EventLoop::builder();
        builder.with_any_thread(true);
        builder.build().unwrap().run_app(&mut app).unwrap();
        assert_eq!(app.page, PAGES.len());
    }
}
