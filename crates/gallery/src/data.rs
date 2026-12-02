//! Datasets for the examples.

use std::rc::Rc;

use gpui_vis::jiff::{Timestamp, civil::Date, tz::TimeZone};

/// One trading day of Apple stock.
pub struct Stock {
    /// The start of the trading day in UTC.
    pub date: Timestamp,
    /// The closing price in US dollars.
    pub close: f64,
}

/// Returns Apple's daily closing price from April 2007 to May 2012, oldest first.
///
/// The data comes from `@visx/mock-data`.
pub fn apple_stock() -> Rc<[Stock]> {
    include_str!("data/apple_stock.csv")
        .lines()
        .skip(1)
        .filter_map(|line| {
            let (date, close) = line.split_once(',')?;
            Some(Stock {
                date: utc_midnight(date)?,
                close: close.parse().ok()?,
            })
        })
        .collect()
}

fn utc_midnight(date: &str) -> Option<Timestamp> {
    let midnight = date.parse::<Date>().ok()?.at(0, 0, 0, 0);
    TimeZone::UTC.to_timestamp(midnight).ok()
}

/// Parses the numbers after the date column of a CSV line.
fn numbers<const N: usize>(columns: &str) -> Option<[f64; N]> {
    let mut numbers = [0.0; N];
    let mut fields = columns.split(',');
    for number in &mut numbers {
        *number = fields.next()?.parse().ok()?;
    }
    Some(numbers)
}

/// The cities in [`CityDay::temperatures`], in order.
pub const CITIES: [&str; 3] = ["New York", "San Francisco", "Austin"];

/// One day of temperatures in three cities.
pub struct CityDay {
    /// The day.
    pub date: Date,
    /// The temperature in each of [`CITIES`], in degrees Fahrenheit.
    pub temperatures: [f64; 3],
}

/// Returns a year of daily temperatures from October 2011, oldest first.
///
/// The data comes from `@visx/mock-data`.
pub fn city_temperatures() -> Rc<[CityDay]> {
    include_str!("data/city_temperature.csv")
        .lines()
        .skip(1)
        .filter_map(|line| {
            let (date, temperatures) = line.split_once(',')?;
            Some(CityDay {
                date: date.parse().ok()?,
                temperatures: numbers(temperatures)?,
            })
        })
        .collect()
}

/// The browsers in [`BrowserDay::shares`], in order.
pub const BROWSERS: [&str; 8] = [
    "Chrome",
    "Internet Explorer",
    "Firefox",
    "Safari",
    "Edge",
    "Opera",
    "Mozilla",
    "Other",
];

/// One day of browser market shares.
pub struct BrowserDay {
    /// The start of the day in UTC.
    pub date: Timestamp,
    /// The share of each of [`BROWSERS`], in percent.
    pub shares: [f64; 8],
}

/// Returns a year of daily browser shares from June 2015, oldest first.
///
/// The data comes from `@visx/mock-data`.
pub fn browser_usage() -> Rc<[BrowserDay]> {
    include_str!("data/browser_usage.csv")
        .lines()
        .skip(1)
        .filter_map(|line| {
            let (date, shares) = line.split_once(',')?;
            Some(BrowserDay {
                date: utc_midnight(date)?,
                shares: numbers(shares)?,
            })
        })
        .collect()
}

/// The mean share of each browser over one month.
pub struct BrowserMonth {
    /// The first day of the month.
    pub first_day: Date,
    /// The mean share of each of [`BROWSERS`], in percent.
    pub shares: [f64; 8],
}

/// Returns [`browser_usage`] averaged over each month, oldest first.
pub fn monthly_browser_usage() -> Rc<[BrowserMonth]> {
    let mut months: Vec<(BrowserMonth, f64)> = Vec::new();
    for day in browser_usage().iter() {
        let first_day = TimeZone::UTC.to_datetime(day.date).date().first_of_month();
        if months.last().map(|(month, _)| month.first_day) != Some(first_day) {
            let shares = [0.0; 8];
            months.push((BrowserMonth { first_day, shares }, 0.0));
        }
        if let Some((month, days)) = months.last_mut() {
            for (sum, share) in month.shares.iter_mut().zip(day.shares) {
                *sum += share;
            }
            *days += 1.0;
        }
    }
    months
        .into_iter()
        .map(|(mut month, days)| {
            month.shares = month.shares.map(|sum| sum / days);
            month
        })
        .collect()
}

/// How often each letter occurs in English text, as a share of all letters.
///
/// The data comes from `@visx/mock-data`.
pub const LETTER_FREQUENCIES: [(&str, f64); 26] = [
    ("A", 0.08167),
    ("B", 0.01492),
    ("C", 0.02782),
    ("D", 0.04253),
    ("E", 0.12702),
    ("F", 0.02288),
    ("G", 0.02015),
    ("H", 0.06094),
    ("I", 0.06966),
    ("J", 0.00153),
    ("K", 0.00772),
    ("L", 0.04025),
    ("M", 0.02406),
    ("N", 0.06749),
    ("O", 0.07507),
    ("P", 0.01929),
    ("Q", 0.00095),
    ("R", 0.05987),
    ("S", 0.06327),
    ("T", 0.09056),
    ("U", 0.02758),
    ("V", 0.00978),
    ("W", 0.0236),
    ("X", 0.0015),
    ("Y", 0.01974),
    ("Z", 0.00074),
];

/// A repeatable source of numbers that look random, so every screenshot shows the same chart.
struct Sequence(u64);

impl Sequence {
    /// Returns the next number, from 0 up to but not including 1.
    fn next(&mut self) -> f64 {
        // Knuth's MMIX linear congruential generator.
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Returns `count` invented rows of `layers` positive numbers that rise and fall smoothly.
///
/// This is Lee Byron's test data generator, which d3's streamgraph examples use.
pub fn bumps(layers: usize, count: usize) -> Vec<Vec<f64>> {
    let mut sequence = Sequence(7);
    let mut rows = vec![vec![0.0; layers]; count];
    for layer in 0..layers {
        for _ in 0..5 {
            let height = 1.0 / (0.1 + sequence.next());
            let middle = 2.0 * sequence.next() - 0.5;
            let narrowness = 10.0 / (0.1 + sequence.next());
            for (index, row) in rows.iter_mut().enumerate() {
                let distance = (index as f64 / count as f64 - middle) * narrowness;
                row[layer] += height * (-distance * distance).exp();
            }
        }
    }
    rows
}

/// Returns `count` invented values, each a small random step from the one before.
pub fn random_walk(count: usize) -> Rc<[f64]> {
    let mut sequence = Sequence(3);
    let mut value = 0.0;
    (0..count)
        .map(|_| {
            value += sequence.next() - 0.5;
            value
        })
        .collect()
}

/// Returns `count` invented points in two loose clusters.
pub fn clustered_points(count: usize) -> Rc<[(f64, f64)]> {
    let mut sequence = Sequence(42);
    let mut normal = move || {
        // The Box-Muller transform.
        let radius = (-2.0 * (1.0 - sequence.next()).ln()).sqrt();
        radius * (std::f64::consts::TAU * sequence.next()).cos()
    };
    (0..count)
        .map(|index| {
            let (x, y) = (normal(), normal());
            if index % 3 == 0 {
                (6.0 + 1.2 * x, 3.0 + 0.8 * y)
            } else {
                (2.5 + x, 5.5 + 0.6 * x + 0.9 * y)
            }
        })
        .collect()
}

/// Returns `count` points along the Rössler attractor, seen from above and scaled to span -1 to 1.
pub fn roessler_attractor(count: usize) -> Rc<[(f64, f64)]> {
    let seen_from_above = |point: [f64; 3]| (point[0], point[1]);
    roessler_trajectory(count)
        .into_iter()
        .map(seen_from_above)
        .collect()
}

/// Returns `count` points along the Rössler attractor as x, y and z, each scaled to span -1 to 1.
///
/// The steps and the starting point are those of jupyter-scatter's example
/// notebook, which took them from Ricky Reusser's "Selecting the Right
/// Opacity for 2D Point Clouds".
pub fn roessler_trajectory(count: usize) -> Vec<[f64; 3]> {
    let (a, b, c, step) = (0.2, 0.2, 5.7, 0.006);
    let slope = |(x, y, z): (f64, f64, f64)| (-y - z, x + a * y, b + z * (x - c));
    let moved = |(x, y, z): (f64, f64, f64), (dx, dy, dz): (f64, f64, f64), by: f64| {
        (x + by * dx, y + by * dy, z + by * dz)
    };
    let mut at = (2.644838333129883, 4.060488700866699, 2.8982460498809814);
    let mut points: Vec<[f64; 3]> = (0..count)
        .map(|_| {
            // The midpoint method: the slope half a step ahead carries the whole step.
            let halfway = moved(at, slope(at), 0.5 * step);
            at = moved(at, slope(halfway), step);
            [at.0, at.1, at.2]
        })
        .collect();
    for axis in 0..3 {
        let nothing = (f64::INFINITY, f64::NEG_INFINITY);
        let (least, greatest) = points.iter().fold(nothing, |extent, point| {
            (extent.0.min(point[axis]), extent.1.max(point[axis]))
        });
        for point in &mut points {
            point[axis] = (point[axis] - least) / ((greatest - least) / 2.0) - 1.0;
        }
    }
    points
}

/// Returns a grid of `columns` by `rows` invented values from 0 to 1, row by row.
///
/// Broad waves and a ring of ripples show from afar. Finer waves, a few
/// dozen cells long, show once the view closes in. The rows are made on
/// several threads, because the benchmark grids hold up to hundreds of
/// millions of cells.
pub fn rippled_surface(columns: usize, rows: usize) -> Vec<f32> {
    // A number from 0 to 1 that depends on the cell alone, so rows can be made apart.
    let noise = |cell: u64| {
        let mut mixed = cell.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    };
    let value = move |column: usize, row: usize| {
        let (x, y) = (column as f32 / columns as f32, row as f32 / rows as f32);
        let waves = (7.0 * x).sin() * (5.0 * y).cos() + 0.6 * (13.0 * (x + y)).sin();
        let distance = ((x - 0.62).powi(2) + (y - 0.4).powi(2)).sqrt();
        let ripples = 0.35 * (90.0 * distance).cos() * (-4.0 * distance).exp();
        let fine = 0.2 * (column as f32 / 37.0).sin() * (row as f32 / 11.0).cos();
        let grain = 0.12 * (noise((row * columns + column) as u64) - 0.5);
        ((waves + ripples + fine + grain + 1.8) / 3.7).clamp(0.0, 1.0)
    };
    let mut values = vec![0.0; columns * rows];
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let rows_per_thread = rows.div_ceil(threads.min(16)).max(1);
    std::thread::scope(|scope| {
        let bands = values.chunks_mut((columns * rows_per_thread).max(1));
        for (band, cells) in bands.enumerate() {
            scope.spawn(move || {
                let first_row = band * rows_per_thread;
                for (row, line) in cells.chunks_mut(columns.max(1)).enumerate() {
                    for (column, cell) in line.iter_mut().enumerate() {
                        *cell = value(column, first_row + row);
                    }
                }
            });
        }
    });
    values
}

/// Returns `count` invented points spread evenly over the unit square.
pub fn scattered_points(count: usize) -> Rc<[(f64, f64)]> {
    let mut sequence = Sequence(11);
    (0..count)
        .map(|_| (sequence.next(), sequence.next()))
        .collect()
}

/// A city's temperatures over a year, in degrees Celsius.
pub struct Climate {
    /// The city's name.
    pub city: &'static str,
    /// The mean daily low of each month, January first.
    pub lows: [f64; 12],
    /// The mean daily high of each month, January first.
    pub highs: [f64; 12],
}

/// The short names of the months, January first.
pub const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Returns rounded monthly temperature normals for two cities. They are sample values, not a source.
pub fn climates() -> [Climate; 2] {
    [
        Climate {
            city: "New York",
            lows: [
                -2.8, -1.7, 1.8, 7.1, 12.2, 17.6, 20.5, 19.9, 16.0, 10.0, 5.3, 0.0,
            ],
            highs: [
                3.5, 5.3, 9.8, 16.2, 21.6, 26.3, 29.1, 28.2, 24.3, 18.0, 12.1, 6.4,
            ],
        },
        Climate {
            city: "San Francisco",
            lows: [
                7.8, 8.9, 9.4, 10.0, 11.1, 12.2, 12.8, 13.3, 13.3, 12.8, 10.6, 8.3,
            ],
            highs: [
                13.9, 15.6, 16.7, 17.8, 18.9, 20.6, 20.6, 21.1, 22.8, 21.7, 17.8, 13.9,
            ],
        },
    ]
}

/// One product scored from 0 to 10 on each of [`TRAITS`].
pub struct Scores {
    /// The product's name.
    pub name: &'static str,
    /// One score for each trait, in the order of [`TRAITS`].
    pub scores: [f64; 6],
}

/// What each entry of [`Scores::scores`] rates.
pub const TRAITS: [&str; 6] = [
    "Cushioning",
    "Grip",
    "Low weight",
    "Durability",
    "Breathability",
    "Value",
];

/// Returns invented scores for three running shoes.
pub fn shoe_scores() -> [Scores; 3] {
    [
        Scores {
            name: "Trail",
            scores: [6.0, 9.5, 4.0, 9.0, 5.0, 6.5],
        },
        Scores {
            name: "Road",
            scores: [9.0, 5.0, 6.5, 7.0, 7.5, 7.0],
        },
        Scores {
            name: "Track",
            scores: [3.0, 7.0, 9.5, 4.0, 9.0, 4.5],
        },
    ]
}

/// A package or a class of the Flare visualization toolkit.
pub struct Package {
    /// The name without the packages above it.
    pub name: &'static str,
    /// The size of a class in bytes. A package has none of its own.
    pub size: f64,
    /// The rank of the root's package that holds this one. The largest is 0.
    pub group: usize,
    /// The packages and classes inside.
    pub children: Vec<Package>,
}

impl Package {
    /// Returns the package with the given name directly under this one.
    pub fn child(&self, name: &str) -> Option<&Package> {
        self.children.iter().find(|child| child.name == name)
    }

    fn total_size(&self) -> f64 {
        self.size + self.children.iter().map(Self::total_size).sum::<f64>()
    }

    fn mark(&mut self, group: usize) {
        self.group = group;
        for child in &mut self.children {
            child.mark(group);
        }
    }
}

/// Returns the class hierarchy of the Flare toolkit, with the size of each class.
///
/// The data comes from d3-hierarchy's tests.
///
/// # Panics
///
/// Panics if the bundled file has no root row.
pub fn flare() -> Rc<Package> {
    // Each row follows its parent, so the open packages form a stack.
    let mut open: Vec<Package> = Vec::new();
    let close = |open: &mut Vec<Package>| {
        if let Some(package) = open.pop()
            && let Some(parent) = open.last_mut()
        {
            parent.children.push(package);
        }
    };
    for line in include_str!("data/flare.csv").lines().skip(1) {
        let Some((id, size)) = line.split_once(',') else {
            continue;
        };
        while open.len() > id.matches('.').count() {
            close(&mut open);
        }
        open.push(Package {
            name: id.rsplit('.').next().unwrap_or(id),
            size: size.parse().unwrap_or(0.0),
            group: 0,
            children: Vec::new(),
        });
    }
    while open.len() > 1 {
        close(&mut open);
    }
    let mut flare = open.pop().expect("the file has a root row");
    let mut by_size: Vec<&mut Package> = flare.children.iter_mut().collect();
    by_size.sort_by(|a, b| b.total_size().total_cmp(&a.total_size()));
    for (rank, package) in by_size.into_iter().enumerate() {
        package.mark(rank);
    }
    Rc::new(flare)
}

/// Named nodes and the flows between them.
pub struct Flows {
    /// The name of each node.
    pub names: Vec<&'static str>,
    /// Each flow as `(source, target, amount)`, with nodes as indices into `names`.
    pub links: Vec<(usize, usize, f64)>,
}

/// Returns a forecast of the United Kingdom's energy flows in 2050, in terawatt hours.
///
/// The data comes from d3-sankey's tests.
pub fn energy() -> Rc<Flows> {
    let mut flows = Flows {
        names: Vec::new(),
        links: Vec::new(),
    };
    for line in include_str!("data/energy.csv").lines().skip(1) {
        let mut columns = line.split(',');
        let (Some(source), Some(target), Some(amount)) =
            (columns.next(), columns.next(), columns.next())
        else {
            continue;
        };
        let mut node = |name: &'static str| {
            let known = flows.names.iter().position(|&known| known == name);
            known.unwrap_or_else(|| {
                flows.names.push(name);
                flows.names.len() - 1
            })
        };
        let link = (node(source), node(target), amount.parse().unwrap_or(0.0));
        flows.links.push(link);
    }
    Rc::new(flows)
}

/// The districts in [`COMMUTES`], in order.
pub const DISTRICTS: [&str; 5] = ["Harbor", "Old Town", "Uptown", "Eastside", "Hills"];

/// Invented daily commutes between five districts, in thousands. A row is where people live and a column where they work.
pub const COMMUTES: [[f64; 5]; 5] = [
    [12.0, 9.5, 4.0, 2.5, 0.5],
    [6.0, 18.0, 7.5, 3.0, 1.0],
    [3.5, 11.0, 9.0, 4.5, 2.0],
    [5.0, 8.5, 6.0, 7.0, 0.5],
    [1.5, 6.5, 5.5, 1.0, 2.0],
];

/// People who know each other.
pub struct Acquaintances {
    /// Each person's name and place, with both coordinates between 0 and 1.
    pub people: Vec<(&'static str, (f64, f64))>,
    /// Each pair of people who know each other, as indices into `people`.
    pub ties: Vec<(usize, usize)>,
}

/// Returns an invented group of acquaintances in three circles of friends.
pub fn acquaintances() -> Acquaintances {
    Acquaintances {
        people: vec![
            ("Ada", (0.18, 0.30)),
            ("Ben", (0.08, 0.58)),
            ("Cleo", (0.27, 0.66)),
            ("Dev", (0.36, 0.40)),
            ("Eli", (0.52, 0.18)),
            ("Fay", (0.66, 0.34)),
            ("Gus", (0.50, 0.56)),
            ("Hana", (0.74, 0.12)),
            ("Ivo", (0.84, 0.52)),
            ("Jun", (0.68, 0.74)),
            ("Kit", (0.92, 0.80)),
            ("Lena", (0.42, 0.88)),
        ],
        ties: vec![
            (0, 1),
            (0, 2),
            (0, 3),
            (1, 2),
            (2, 3),
            (3, 4),
            (3, 6),
            (4, 5),
            (4, 7),
            (5, 6),
            (5, 7),
            (5, 8),
            (6, 9),
            (6, 11),
            (8, 9),
            (8, 10),
            (9, 10),
            (9, 11),
            (2, 11),
        ],
    }
}
