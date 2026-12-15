//! The field's UI: a health bar and a count of bandits while playing, and the title, pause and end screens.

use crate::game::SPIRIT;
use snowdrop::app::Ask;
use snowdrop::ui::{self, Menu, Ui, UiInput, DIM, GOLD, RED, WHITE};

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Title,
    Playing,
    Paused,
    Won,
    Lost,
}

/// How the fight stands, as the HUD shows it.
pub struct Standing {
    /// 0..1.
    pub health: f32,
    pub foes: usize,
    pub foes_at_start: usize,
    /// 0 to `game::SPIRIT`.
    pub spirit: f32,
    /// Seconds since the player died, or since the last bandit did.
    pub over_for: Option<(bool, f32)>,
}

pub struct Hud {
    pub screen: Screen,
    menu: Menu,
    /// The health the bar showed last frame: lost health drains away behind the bar.
    shown: f32,
}

/// A browser page cannot be closed from inside, so there the menus have no Quit.
const CAN_QUIT: bool = !cfg!(target_arch = "wasm32");

fn menu(screen: Screen) -> Menu {
    let (heading, mut items): (&str, Vec<&str>) = match screen {
        Screen::Title => ("THE FIELD", vec!["Play"]),
        Screen::Paused => ("PAUSED", vec!["Resume", "Start again"]),
        Screen::Won => ("THE FIELD IS QUIET", vec!["Play again"]),
        Screen::Lost => ("YOU FELL", vec!["Try again"]),
        Screen::Playing => ("", vec![]),
    };
    if CAN_QUIT && screen != Screen::Playing {
        items.push("Quit");
    }
    Menu::new(heading, &items)
}

impl Hud {
    pub fn new(screen: Screen) -> Hud {
        Hud { screen, menu: menu(screen), shown: 1.0 }
    }

    fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.menu = menu(screen);
    }

    pub fn draw(&mut self, ui: &mut Ui, input: &UiInput, now: &Standing) -> Ask {
        // the end screens come up a moment after the last blow
        if self.screen == Screen::Playing {
            match now.over_for {
                Some((won, t)) if t > 1.4 => self.go(if won { Screen::Won } else { Screen::Lost }),
                _ if input.back => self.go(Screen::Paused),
                _ => {}
            }
        } else if self.screen == Screen::Paused && input.back {
            self.go(Screen::Playing);
            return Ask::Nothing;
        }

        if self.screen != Screen::Title {
            // health, top left: what was just lost shows pale for a moment
            self.shown = if now.health >= self.shown { now.health } else { (self.shown - 0.012).max(now.health) };
            let (x, y, w) = (6.0, 6.0, 74.0);
            ui.bar(x, y, w, 7.0, self.shown, [236, 214, 186, 255], [52, 22, 24, 255]);
            ui.rect(x + 1.0, y + 1.0, ((w - 2.0) * now.health.clamp(0.0, 1.0)).ceil(), 5.0, RED);
            // spirit, under it: a box for each whole one, the next filling up
            for n in 0..SPIRIT as usize {
                let part = (now.spirit - n as f32).clamp(0.0, 1.0);
                ui.bar(x + n as f32 * 18.0, y + 9.0, 16.0, 5.0, part, if part >= 1.0 { [126, 214, 206, 255] } else { [70, 112, 122, 255] }, [22, 34, 44, 255]);
            }
            // bandits, top right: a mark for each, hollow once it is down
            let total = now.foes_at_start.max(now.foes);
            let right = ui.size[0] - 6.0;
            for n in 0..total {
                let mx = right - (total - n) as f32 * 7.0;
                ui.rect(mx, y, 6.0, 7.0, ui::INK);
                if n < now.foes {
                    ui.rect(mx + 1.0, y + 1.0, 4.0, 5.0, GOLD);
                }
            }
        }
        if self.screen == Screen::Playing {
            return Ask::Nothing;
        }

        ui.dim(if self.screen == Screen::Title { 0.35 } else { 0.5 });
        self.menu.draw(ui);
        let hints = ["WASD run   J or click strike   Space dash", "F or right click guard   K whirl   I gale", "M sound   Esc pause"];
        for (hint, up) in hints.into_iter().zip([38.0, 26.0, 14.0]) {
            if ui::width(hint, 1.0) < ui.size[0] - 8.0 {
                ui.centred(ui.size[1] - up, 1.0, DIM, hint);
            }
        }
        if self.screen == Screen::Won {
            ui.centred(ui.size[1] * 0.5 - 20.0, 1.0, WHITE, "No bandit is left standing.");
        }
        match (self.screen, self.menu.step(input, ui.size).map(|i| self.menu.items[i].as_str())) {
            (_, Some("Quit")) => Ask::Quit,
            (Screen::Title, Some(_)) | (Screen::Paused, Some("Resume")) => {
                self.go(Screen::Playing);
                Ask::Nothing
            }
            (_, Some(_)) => Ask::Restart,
            _ => Ask::Nothing,
        }
    }
}
