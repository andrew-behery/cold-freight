// Matches faceplate() in controls.hpp. The style never changes a hit box.
#[derive(Clone, Copy, PartialEq)]
#[repr(i32)]
enum Finish {
    Deploy,
    Steel,
    Warning,
    Tab,
    Selected,
    Disabled,
    Row,
    Cap,
    Navigation,
    Fitted,
}

fn keycap(right: f32, y: f32, key: &str) -> f32 {
    let width = (key.len() as f32 * 8. + 16.).max(25.);
    pic(
        35,
        Finish::Cap as i32 * 4,
        width as i32,
        23,
        v(right - width, y - 11.),
        1.,
        1.,
    );
    text(right - width * 0.5, y - 1., 13, WHITE, 1, 2, key);
    width + 10.
}

fn legend(name: &str) -> (&str, Option<&str>) {
    if let Some((name, key)) = name.rsplit_once("  ") {
        let key = key.trim_matches(['[', ']', ' ']);
        if matches!(
            key,
            "SPACE" | "ESC" | "Esc" | "TAB" | "ENTER" | "F2" | "?" | "T" | "N"
        ) {
            return (name.trim_end(), Some(key));
        }
    }
    (name, None)
}

impl UI {
    // Return the text baseline, including the short travel of a depressed switch.
    fn plate(&self, at: V, size: V, cmd: Cmd, finish: Finish) -> f32 {
        let enabled = finish != Finish::Disabled;
        let down = enabled && self.down(cmd);
        let hot = enabled && self.hover == Some(cmd);
        let style = finish as i32 * 4 + if down { 2 } else { i32::from(hot) };
        pic(35, style, size.x as i32, size.y as i32, at, 1., 1.);
        if hot && !down {
            let step = ((self.t - self.focus_time) * 7.5).clamp(0., 1.);
            let width = (size.x - 20.) * (1. - (1. - step).powi(3));
            let tint = match finish {
                Finish::Warning => RED,
                Finish::Deploy => 0xffefb6,
                _ => GOLD,
            };
            rect(at.x + 10., at.y + 1., width, 2., tint, 242)
        }
        at.y + size.y * 0.5 + if down { 1. } else { -1. }
    }

    #[allow(clippy::too_many_arguments)]
    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, name: &str, cmd: Cmd, on: bool) {
        use Finish::*;
        let warn = matches!(
            cmd,
            Cmd::Wipe
                | Cmd::Forfeit
                | Cmd::Drop(_)
                | Cmd::Profiles(ProfileCmd::Delete | ProfileCmd::Erase)
        );
        let locked = name.starts_with("Tier ");
        let disabled = locked
            || matches!(cmd, Cmd::Scroll(j,d) if (d<0 && self.scroll[j]==0) || (d>0 && self.scroll[j]==self.max[j]));
        let hot = !disabled && self.target(x, y, w, h, cmd);
        let finish = match cmd {
            _ if disabled => Disabled,
            _ if warn => Warning,
            Cmd::Fit(_) if on => Fitted,
            Cmd::Shop(_) if on => Selected,
            Cmd::Shop(_) => Tab,
            _ if on => Deploy,
            _ => Steel,
        };
        let cy = self.plate(v(x, y), v(w, h), cmd, finish);
        let col = match finish {
            Disabled => 0x98a29e,
            Deploy => 0x141512,
            Warning => 0xffb098,
            Fitted => 0xbde7cb,
            Selected => GOLD,
            _ if hot => 0xffde9e,
            _ => WHITE,
        };
        if let Cmd::Scroll(_, dir) = cmd {
            let dx = 3. * dir as f32;
            for i in 0..2 {
                let cx = x + w * 0.5 + i as f32;
                line(v(cx - dx, cy - 6.), v(cx + dx, cy), col, 246);
                line(v(cx + dx, cy), v(cx - dx, cy + 6.), col, 246);
            }
            return;
        }
        let (title, hint) = legend(name);
        let reserved = hint.map_or(0., |key| {
            keycap(x + w - 12., cy + 1., &key.to_ascii_uppercase())
        });
        let icon = match cmd {
            _ if locked => Some(7),
            _ if finish == Deploy => Some(0),
            _ if warn => Some(8),
            Cmd::Store(_) | Cmd::Empty => Some(10),
            Cmd::Pack(_) | Cmd::Take(_) => Some(11),
            Cmd::Fit(_) | Cmd::Fix(_) => Some(3),
            Cmd::Buy(_) | Cmd::Sell(_) | Cmd::Cash => Some(12),
            Cmd::Edit(usize::MAX) | Cmd::Equip(_) | Cmd::Quick => Some(2),
            Cmd::Page(HELP) => Some(6),
            Cmd::Profiles(ProfileCmd::Open | ProfileCmd::Rename) => Some(13),
            Cmd::Back
            | Cmd::Quit
            | Cmd::Page(MENU)
            | Cmd::Close
            | Cmd::Profiles(ProfileCmd::Back) => Some(14),
            _ => None,
        };
        let large = h >= 46.;
        let left = if finish == Deploy {
            56.
        } else if icon.is_some() && w >= 145. {
            39.
        } else if icon.is_some() {
            25.
        } else {
            0.
        };
        if let Some(i) = icon {
            let sz = if finish == Deploy {
                25.
            } else if large {
                23.
            } else if w < 115. {
                16.
            } else {
                19.
            };
            symbol(i, x + left * 0.52, cy + 0.5, sz);
        }
        let align_left = w >= 145. && (reserved > 0. || left > 0.);
        let tx = if align_left {
            x + left + 3.
        } else {
            x + (w + left - reserved) * 0.5
        };
        let size = if large {
            21
        } else if h >= 39. {
            18
        } else {
            16
        };
        let name = title.to_uppercase();
        let name = CString::new(name).unwrap();
        unsafe {
            txt(
                name.as_ptr(),
                tx,
                cy,
                size,
                col,
                i32::from(!align_left),
                1,
                w - left - reserved - 14.,
            )
        }
    }
}
