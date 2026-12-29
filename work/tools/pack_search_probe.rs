
// Fork-only: real key presses on the options pages with a pack or mod search, handled as the window's Options arm does
// (`game.rs`: the shortcut by letter first, then the key with its text).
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
    const SIZE: (f32, f32) = (480.0, 320.0);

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
        atlas: HudAtlas,
        s: Settings,
        ui: OptionsUi,
        board: MemoryClipboard,
        mods: winit::keyboard::ModifiersState,
        page: usize,
        seen: Vec<String>,
    }
    const PAGES: [&str; 3] = ["packs", "mods", "online"];
    impl App {
        fn value(&self) -> String {
            match PAGES[self.page] {
                "packs" => self.ui.pack_screen.as_ref().unwrap().search.value.clone(),
                "mods" => self.ui.mods_screen.as_ref().unwrap().search.value.clone(),
                _ => self.ui.pack_screen.as_ref().unwrap().browser_search.value.clone(),
            }
        }
        fn open(&mut self) {
            self.ui = OptionsUi::default();
            self.ui.pack_browser = true;
            match PAGES[self.page] {
                "mods" => {
                    self.ui.show(Page::Mods);
                    self.ui.click(&mut self.s, &self.atlas, 60.0, 16.0, SIZE, [480, 320], false, false);
                }
                page => {
                    self.ui.show(Page::Packs);
                    let (x, y) = {
                        let m = crate::screen_draw::Measure(&self.atlas.font);
                        self.ui.packs(&self.atlas, SIZE).add_button(&m)
                    };
                    if page == "online" {
                        let (x, y) = (x as f32 + 2.0, y as f32 + 2.0);
                        self.ui.click(&mut self.s, &self.atlas, x, y, SIZE, [480, 320], false, false);
                        assert!(self.ui.pack_screen.as_ref().unwrap().browser.is_some());
                    }
                }
            }
            assert!(self.ui.typing(), "the search has the focus");
        }
    }
    impl ApplicationHandler for App {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            let attr = Window::default_attributes().with_title("PackSearchKeys");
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
                let p = self.ui.pack_screen.as_ref();
                println!(
                    "RESULT {:<6} [{}] hidden_list={:?} sent={:?}",
                    PAGES[self.page],
                    self.seen.join(" "),
                    p.filter(|_| self.page == 2).map(|p| p.search.value.clone()),
                    p.and_then(|p| p.browser.as_ref()).map(|b| b.query.clone()),
                );
                self.seen.clear();
                self.page += 1;
                if self.page == PAGES.len() {
                    el.exit();
                } else {
                    self.open();
                }
                return;
            }
            // The frame takes the search's results in, so the next one may start.
            if let Some(b) = self.ui.pack_screen.as_mut().and_then(|p| p.browser.as_mut()) {
                while b.poll().is_some() {}
            }
            let letter = shortcut_letter(&event.logical_key, event.physical_key);
            let ctrl = self.mods.control_key();
            let took = edit_shortcut(letter, ctrl, self.mods.shift_key(), false)
                .is_some_and(|shortcut| self.ui.shortcut(&self.atlas, shortcut, &mut self.board));
            if !took {
                self.ui.modifiers = u32::from(ctrl) * 2;
                self.ui.key_modifiers(
                    &mut self.s,
                    &self.atlas,
                    key,
                    event.text.as_deref(),
                    self.mods.shift_key(),
                );
            }
            let name = format!("{key:?}");
            self.seen.push(format!(
                "{}{}={:?}",
                if ctrl { "Ctrl+" } else { "" },
                name.trim_start_matches("Key"),
                self.value()
            ));
        }
    }

    #[test]
    fn x11_pack_search_keys() {
        static STUB: Stub = Stub;
        let _ = horizon_hooks::pack_browser::register(&STUB);
        let mut app = App {
            window: None,
            atlas: crate::hud::test_atlas(),
            s: Settings::default(),
            ui: OptionsUi::default(),
            board: MemoryClipboard("sky".into()),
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
