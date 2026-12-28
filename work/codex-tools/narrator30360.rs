// Fork-only input harness. Each X11 event goes through both shortcut readers.
use horizon_client_render::{clipboard, settings::Settings};
use horizon_narrator::Status;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

mod previous {
    use winit::keyboard::{Key, KeyCode, PhysicalKey};
    include!(concat!(env!("RUNNER_TEMP"), "/old_letter.rs"));
}
mod narrator {
    use super::{Settings, Status};
    include!(concat!(env!("RUNNER_TEMP"), "/client_hotkey.rs"));
}

fn transition(letter: Option<char>, ctrl: bool) -> Status {
    let mut settings = Settings::default();
    assert_eq!(settings.narrator(), Status::Off);
    let enabled = settings.file.bool("narratorHotkey");
    assert!(enabled);
    let active = horizon_narrator::is_active();
    assert!(active);
    if narrator::is_hotkey(true, ctrl, letter, false, active, enabled) {
        narrator::cycle_status(&mut settings);
    }
    assert!(!narrator::is_hotkey(
        true, ctrl, letter, true, active, enabled
    ));
    assert!(!narrator::is_hotkey(
        true, ctrl, letter, false, active, false
    ));
    settings.narrator()
}

#[derive(Default)]
struct Harness {
    window: Option<Window>,
    ctrl: bool,
    count: usize,
}

impl ApplicationHandler for Harness {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        let attr = Window::default_attributes().with_title("Narrator30360");
        self.window = Some(el.create_window(attr).unwrap());
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::ModifiersChanged(mods) => self.ctrl = mods.state().control_key(),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if event.state == ElementState::Pressed
                && !event.repeat
                && event.physical_key == PhysicalKey::Code(KeyCode::KeyB) =>
            {
                let layout = std::env::args().nth(1).unwrap();
                let key = &event.logical_key;
                let old = transition(
                    previous::shortcut_letter(key, event.physical_key),
                    self.ctrl,
                );
                let new = transition(
                    clipboard::shortcut_letter(key, event.physical_key),
                    self.ctrl,
                );
                println!(
                    "layout={layout} physical=B logical={key:?} ctrl={} before=Off->{old:?} after=Off->{new:?}",
                    self.ctrl
                );
                assert_eq!(self.ctrl, self.count == 1);
                let expected = match layout.as_str() {
                    "ru" => "и",
                    "us" => "b",
                    "dvorak" => "x",
                    _ => unreachable!(),
                };
                assert_eq!(key.to_text(), Some(expected));
                assert_eq!(
                    old,
                    if self.ctrl && layout == "us" {
                        Status::All
                    } else {
                        Status::Off
                    }
                );
                assert_eq!(
                    new,
                    if self.ctrl && layout != "dvorak" {
                        Status::All
                    } else {
                        Status::Off
                    }
                );
                self.count += 1;
                if self.count == 2 {
                    el.exit();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    horizon_narrator::init();
    let mut app = Harness::default();
    EventLoop::new().unwrap().run_app(&mut app).unwrap();
    assert_eq!(app.count, 2);
    horizon_narrator::destroy();
}
