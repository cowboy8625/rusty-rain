use crate::{Clock, cli::Grouping};

use super::{Parser, Rain, cli::Cli};
use ezemoji::CharGroup;
use pretty_assertions::assert_eq;
use std::{
    fmt::Write,
    time::{Duration, Instant},
};

#[derive(Debug)]
struct TestClock {
    now: Instant,
}

impl Default for TestClock {
    fn default() -> Self {
        Self {
            now: Instant::now(),
        }
    }
}

impl Clock for TestClock {
    fn now(&self) -> std::time::Instant {
        self.now
    }

    fn advance(&mut self, duration: Duration) {
        self.now += duration
    }
}

struct SnapshotOptions {
    label: String,
    cycles: usize,
    width: usize,
    height: usize,
    direction: super::Direction,
    group: CharGroup,
}

impl Default for SnapshotOptions {
    fn default() -> Self {
        Self {
            label: String::new(),
            cycles: 25,
            width: 40,
            height: 20,
            direction: super::Direction::Down,
            group: CharGroup::BIN,
        }
    }
}

fn display<const N: usize>(id: usize, window: &mut String, rain: &Rain<N>) {
    let width = rain.width;
    let height = rain.height;
    let id_str = format!("{:02X}", id);
    write!(
        window,
        "{:-^width$}\n",
        id_str,
        width = width * rain.char_width + 5
    )
    .unwrap();
    for (i, chunk) in rain.screen_buffer.chunks(width).enumerate() {
        write!(window, "{:02X} |", i).unwrap();
        write!(
            window,
            "{}|",
            &chunk
                .iter()
                .map(|c| c.display(rain.char_width))
                .collect::<String>()
        )
        .unwrap();
        if i == height {
            continue;
        }
        write!(window, "\n").unwrap();
    }
}

fn set_up_snapshot(options: SnapshotOptions) {
    let SnapshotOptions {
        label,
        cycles,
        width,
        height,
        group,
        direction,
    } = options;
    let mut cli = Cli::parse();
    cli.group = Grouping::from(group);
    cli.direction = direction;
    let mut rain = Rain::<1024>::new(width, height, &cli, TestClock::default());
    let mut window = String::new();
    for id in 0..cycles {
        rain.update();
        rain.update_screen_buffer().unwrap();
        display(id, &mut window, &rain);

        rain.clock.advance(Duration::from_millis(100));
    }
    insta::assert_snapshot!(label, window);
}

macro_rules! snapshot {
    ($name:ident) => {
        #[test]
        fn $name() {
            set_up_snapshot(SnapshotOptions {
                label: stringify!($name).replace("test_", "").to_string(),
                ..Default::default()
            });
        }
    };
    ($name:ident, $cycles:expr,$width:expr, $height:expr, $direction:expr, $group:expr) => {
        #[test]
        fn $name() {
            set_up_snapshot(SnapshotOptions {
                label: stringify!($name).replace("test_", "").to_string(),
                cycles: $cycles,
                width: $width,
                height: $height,
                direction: $direction,
                group: $group,
            });
        }
    };
}

snapshot!(test_screen_buffer);
snapshot!(
    test_screen_buffer_direction_right_emoji_moon_double_width,
    50,
    32,
    10,
    super::Direction::Right,
    CharGroup::MOON
);
snapshot!(
    test_screen_buffer_direction_left_emoji_crab_double_width,
    50,
    32,
    10,
    super::Direction::Left,
    CharGroup::CRAB
);
snapshot!(
    test_large_letters,
    50,
    32,
    10,
    super::Direction::Down,
    CharGroup::LARGELETTERS
);

#[test]
fn test_character_groups() {
    let mut window = String::new();
    let frame = 25;
    for group in [
        "all",
        "alphalow",
        "alphanum",
        "alphaup",
        "arrow",
        "bin",
        "braille",
        "cards",
        "classic",
        "clock",
        "crab",
        "dominosh",
        "dominosv",
        "earth",
        "emojis",
        "jap",
        "large-letters",
        "lettered-cubes",
        "moon",
        "num",
        "numbered-balls",
        "open-source",
        "pglangs",
        "plants",
        "shapes",
        "smile",
    ] {
        let cli = Cli::try_parse_from(["rusty-rain", "--group", group]).unwrap();
        let mut rain = Rain::<1024>::new(24, 10, &cli, TestClock::default());
        for _ in 0..frame {
            rain.clock.advance(Duration::from_millis(100));
            rain.update();
            rain.update_screen_buffer().unwrap();
        }
        writeln!(window, "--group {group}").unwrap();
        display(frame, &mut window, &rain);
    }
    insta::assert_snapshot!("character_groups", window);
}

#[test]
fn test_gen_shade_color() {
    use super::{Color, gen_shade_color};
    use pretty_assertions::assert_eq;
    const TRUE_BLACK: Color = Color::Rgb { r: 0, g: 0, b: 0 };
    let bc = Color::Rgb { r: 0, g: 255, b: 0 };
    let length = 10;

    let colors = gen_shade_color(bc, TRUE_BLACK, length);

    assert_eq!(colors.len(), length as usize);
    assert_eq!(colors.first(), Some(&Color::Rgb { r: 0, g: 255, b: 0 }));
    assert_eq!(colors.last(), Some(&Color::Rgb { r: 0, g: 0, b: 0 }));
}

#[test]
fn test_random_range() {
    use super::Random;
    let mut random = Random::default();
    assert_eq!(random.random_range(0..10), 1);
    assert_eq!(random.random_range(0..10), 5);
    assert_eq!(random.random_range(0..10), 2);
    assert_eq!(random.random_range(0..10), 5);
    assert_eq!(random.random_range(0..10), 8);
}
