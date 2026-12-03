#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    MainMenu,
    Playing,
}

impl Screen {
    pub const fn after_primary_action(self) -> Self {
        match self {
            Self::MainMenu => Self::Playing,
            Self::Playing => Self::MainMenu,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Screen;

    #[test]
    fn primary_action_switches_between_menu_and_gameplay() {
        assert_eq!(Screen::MainMenu.after_primary_action(), Screen::Playing);
        assert_eq!(Screen::Playing.after_primary_action(), Screen::MainMenu);
    }
}
