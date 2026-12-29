
// Fork-only: real Ctrl+V, Ctrl+A and Ctrl+X on the pack screen while its online search is open.
#[cfg(test)]
mod x11_proof {
    use super::*;
    use crate::clipboard::{MemoryClipboard, edit_shortcut, shortcut_letter};
    use winit::{
        application::ApplicationHandler,
        event::{ElementState, WindowEvent},
        event_loop::{ActiveEventLoop, EventLoop},
        keyboard::{KeyCode as K, PhysicalKey},
        platform::x11::EventLoopBuilderExtX11,
        window::{Window, WindowId},
    };

    struct Stub;
    impl crate::pack_browser::Provider for Stub {
        fn filters(&self) -> &'static [crate::pack_browser::Filter] {
            &[]
        }
        fn search(
            &self,
            _query: &str,
            _chosen: &std::collections::BTreeSet<usize>,
        ) -> Result<Vec<crate::pack_browser::Hit>, String> {
            Ok(Vec::new())
        }
        fn fetch_icon(&self, _url: &str, _max_bytes: usize) -> Result<Vec<u8>, String> {
            Err("unused".into())
        }
        fn download(
            &self,
            _id: &str,
            _game_version: &str,
            _max_bytes: usize,
        ) -> Result<crate::pack_browser::DownloadedPack, String> {
            Err("unused".into())
        }
    }

    struct App {
        window: Option<Window>,
        screen: PackScreen,
        board: MemoryClipboard,
        ctrl: bool,
        count: usize,
    }
    impl ApplicationHandler for App {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            let attr = Window::default_attributes().with_title("PackBrowserKeys");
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
            let PhysicalKey::Code(key @ (K::KeyV | K::KeyA | K::KeyX)) = event.physical_key else {
                return;
            };
            assert!(self.ctrl);
            let letter = shortcut_letter(&event.logical_key, event.physical_key);
            let shortcut = edit_shortcut(letter, self.ctrl, false, false).unwrap();
            let atlas = test_atlas();
            let m = Measure(&atlas.font);
            assert!(self.screen.shortcut(&m, shortcut, &mut self.board));
            println!(
                "RESULT {} Ctrl+{key:?} {:?} online={:?} hidden_list={:?} clipboard={:?}",
                std::env::var("FIELD_LAYOUT").unwrap(),
                event.logical_key,
                self.screen.browser_search.value,
                self.screen.search.value,
                self.board.0
            );
            self.count += 1;
            if self.count == 3 {
                el.exit();
            }
        }
    }

    #[test]
    fn x11_pack_browser_keys() {
        static STUB: Stub = Stub;
        let _ = horizon_hooks::pack_browser::register(&STUB);
        let atlas = test_atlas();
        let m = Measure(&atlas.font);
        let title = tr("resourcePack.title");
        let mut screen = PackScreen::new(&m, title, 480, 320, false, Vec::new(), &[]);
        screen.browsing_allowed = true;
        let (ax, ay) = screen.add_button(&m);
        screen.click(&m, f64::from(ax) + 2.0, f64::from(ay) + 2.0);
        assert!(screen.browser.is_some());
        screen.type_text(&m, "blue ");
        let mut app = App {
            window: None,
            screen,
            board: MemoryClipboard("sky".into()),
            ctrl: false,
            count: 0,
        };
        let mut builder = EventLoop::builder();
        builder.with_any_thread(true);
        builder.build().unwrap().run_app(&mut app).unwrap();
        assert_eq!(app.count, 3);
    }
}
