//! Outlines kept from one frame to the next.
//!
//! A chart that follows the pointer redraws on every move, and most of its
//! paths come out the same. Building a path's outline costs about as much as
//! painting it, so the chart keeps each outline for one frame.

use std::collections::HashMap;

use kurbo::{BezPath, PathEl, Vec2};

/// How a path becomes an outline. The paint is left out, because it does not change the outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Outline {
    Fill,
    Stroke {
        width: f64,
        dash: Option<(f64, f64)>,
    },
}

/// The outlines that the last frame built, of type `T`, and those that this frame has asked for.
pub(crate) struct PathCache<T> {
    last: HashMap<Fingerprint, Vec<Entry<T>>>,
    next: HashMap<Fingerprint, Vec<Entry<T>>>,
}

struct Entry<T> {
    path: BezPath,
    outline: Outline,
    placement: Vec2,
    built: T,
}

/// A few numbers that tell most paths apart. Comparing two long paths in full takes far longer.
#[derive(PartialEq, Eq, Hash)]
struct Fingerprint {
    length: usize,
    /// The end points of the first, middle and last elements.
    samples: [[u64; 2]; 3],
    placement: [u64; 2],
}

impl Fingerprint {
    fn of(path: &BezPath, placement: Vec2) -> Self {
        let elements = path.elements();
        let sample = |index: usize| {
            let end = elements.get(index).and_then(PathEl::end_point);
            end.map_or([0, 0], |end| [end.x.to_bits(), end.y.to_bits()])
        };
        Self {
            length: elements.len(),
            samples: [
                sample(0),
                sample(elements.len() / 2),
                sample(elements.len().saturating_sub(1)),
            ],
            placement: [placement.x.to_bits(), placement.y.to_bits()],
        }
    }
}

impl<T> Default for PathCache<T> {
    fn default() -> Self {
        Self {
            last: HashMap::new(),
            next: HashMap::new(),
        }
    }
}

impl<T: Clone> PathCache<T> {
    /// Returns what `build` makes of `path`, without calling it if this frame
    /// or the last one built the same path, in the same way, at the same place.
    pub(crate) fn built(
        &mut self,
        path: BezPath,
        outline: Outline,
        placement: Vec2,
        build: impl FnOnce(&BezPath) -> T,
    ) -> T {
        let fingerprint = Fingerprint::of(&path, placement);
        let same = |entry: &Entry<T>| {
            entry.outline == outline && entry.placement == placement && entry.path == path
        };
        let this_frame = self.next.get(&fingerprint).into_iter().flatten();
        if let Some(entry) = this_frame.into_iter().find(|entry| same(entry)) {
            return entry.built.clone();
        }
        let last_frame = self.last.get_mut(&fingerprint).and_then(|entries| {
            let index = entries.iter().position(same)?;
            Some(entries.swap_remove(index))
        });
        let entry = last_frame.unwrap_or_else(|| Entry {
            built: build(&path),
            path,
            outline,
            placement,
        });
        let built = entry.built.clone();
        self.next.entry(fingerprint).or_default().push(entry);
        built
    }

    /// Forgets the outlines that this frame did not ask for.
    pub(crate) fn finish_frame(&mut self) {
        self.last = std::mem::take(&mut self.next);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn slant(to: f64) -> BezPath {
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        path.line_to((5.0, to));
        path.line_to((10.0, 0.0));
        path
    }

    /// Asks the cache for `path` and returns the number of builds so far.
    fn ask(
        cache: &mut PathCache<usize>,
        builds: &Cell<usize>,
        path: BezPath,
        outline: Outline,
        placement: (f64, f64),
    ) -> usize {
        cache.built(path, outline, placement.into(), |path| {
            builds.set(builds.get() + 1);
            path.elements().len()
        });
        builds.get()
    }

    #[test]
    fn a_path_from_the_last_frame_is_not_built_again() {
        let (mut cache, builds) = (PathCache::default(), Cell::new(0));
        assert_eq!(
            ask(&mut cache, &builds, slant(5.0), Outline::Fill, (0.0, 0.0)),
            1
        );
        cache.finish_frame();
        assert_eq!(
            ask(&mut cache, &builds, slant(5.0), Outline::Fill, (0.0, 0.0)),
            1
        );
        cache.finish_frame();
        assert_eq!(
            ask(&mut cache, &builds, slant(5.0), Outline::Fill, (0.0, 0.0)),
            1
        );
    }

    #[test]
    fn the_cached_value_is_the_built_one() {
        let mut cache = PathCache::default();
        let first = cache.built(slant(5.0), Outline::Fill, Vec2::ZERO, |_| "first");
        cache.finish_frame();
        let second = cache.built(slant(5.0), Outline::Fill, Vec2::ZERO, |_| "second");
        assert_eq!((first, second), ("first", "first"));
    }

    #[test]
    fn a_different_path_place_or_outline_is_built() {
        let (mut cache, builds) = (PathCache::default(), Cell::new(0));
        let stroke = |width| Outline::Stroke { width, dash: None };
        let dashed = Outline::Stroke {
            width: 1.0,
            dash: Some((2.0, 2.0)),
        };
        ask(&mut cache, &builds, slant(5.0), stroke(1.0), (0.0, 0.0));
        cache.finish_frame();
        // The middle point differs, which changes the fingerprint.
        assert_eq!(
            ask(&mut cache, &builds, slant(6.0), stroke(1.0), (0.0, 0.0)),
            2
        );
        assert_eq!(
            ask(&mut cache, &builds, slant(5.0), stroke(1.0), (1.0, 0.0)),
            3
        );
        assert_eq!(
            ask(&mut cache, &builds, slant(5.0), stroke(2.0), (0.0, 0.0)),
            4
        );
        assert_eq!(ask(&mut cache, &builds, slant(5.0), dashed, (0.0, 0.0)), 5);
        assert_eq!(
            ask(&mut cache, &builds, slant(5.0), Outline::Fill, (0.0, 0.0)),
            6
        );
        assert_eq!(
            ask(&mut cache, &builds, slant(5.0), stroke(1.0), (0.0, 0.0)),
            6
        );
    }

    #[test]
    fn paths_with_one_fingerprint_are_told_apart() {
        let (mut cache, builds) = (PathCache::default(), Cell::new(0));
        let zigzag = |second: f64| {
            let mut path = BezPath::new();
            path.move_to((0.0, 0.0));
            for to in [(1.0, second), (2.0, 0.0), (3.0, 1.0), (4.0, 0.0)] {
                path.line_to(to);
            }
            path
        };
        assert_eq!(
            ask(&mut cache, &builds, zigzag(1.0), Outline::Fill, (0.0, 0.0)),
            1
        );
        assert_eq!(
            ask(&mut cache, &builds, zigzag(2.0), Outline::Fill, (0.0, 0.0)),
            2
        );
        cache.finish_frame();
        assert_eq!(
            ask(&mut cache, &builds, zigzag(2.0), Outline::Fill, (0.0, 0.0)),
            2
        );
        assert_eq!(
            ask(&mut cache, &builds, zigzag(1.0), Outline::Fill, (0.0, 0.0)),
            2
        );
        assert_eq!(
            ask(&mut cache, &builds, zigzag(3.0), Outline::Fill, (0.0, 0.0)),
            3
        );
    }

    #[test]
    fn a_path_drawn_twice_in_a_frame_is_built_once() {
        let (mut cache, builds) = (PathCache::default(), Cell::new(0));
        ask(&mut cache, &builds, slant(5.0), Outline::Fill, (0.0, 0.0));
        assert_eq!(
            ask(&mut cache, &builds, slant(5.0), Outline::Fill, (0.0, 0.0)),
            1
        );
        cache.finish_frame();
        ask(&mut cache, &builds, slant(5.0), Outline::Fill, (0.0, 0.0));
        assert_eq!(
            ask(&mut cache, &builds, slant(5.0), Outline::Fill, (0.0, 0.0)),
            1
        );
    }

    #[test]
    fn a_path_that_skips_a_frame_is_forgotten() {
        let (mut cache, builds) = (PathCache::default(), Cell::new(0));
        ask(&mut cache, &builds, slant(5.0), Outline::Fill, (0.0, 0.0));
        cache.finish_frame();
        cache.finish_frame();
        assert_eq!(
            ask(&mut cache, &builds, slant(5.0), Outline::Fill, (0.0, 0.0)),
            2
        );
    }
}
