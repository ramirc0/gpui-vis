//! The stack generator, after d3-shape's `stack.js`, `order/` and `offset/`.

/// The order in which layers are stacked, bottom first.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::{Stack, StackOrder};
///
/// let rows = [[1.0, 10.0], [2.0, 20.0]];
/// let layers = Stack::new().order(StackOrder::Descending).layers(rows);
/// assert_eq!(layers[1], [(0.0, 10.0), (0.0, 20.0)]);
/// assert_eq!(layers[0], [(10.0, 11.0), (20.0, 22.0)]);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StackOrder {
    /// The order of the columns in each row. d3 calls it `none`.
    #[default]
    Given,
    /// The given order, last column at the bottom.
    Reverse,
    /// The layer with the smallest sum at the bottom.
    Ascending,
    /// The layer with the largest sum at the bottom.
    Descending,
    /// The layer that peaks first at the bottom.
    Appearance,
    /// Layers that peak early in the middle and late ones outside. Made for streamgraphs.
    InsideOut,
}

/// Where the baseline of a stack lies.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::{Stack, StackOffset};
///
/// let layers = Stack::new().offset(StackOffset::Expand).layers([[1.0, 3.0]]);
/// assert_eq!(layers, [[(0.0, 0.25)], [(0.25, 1.0)]]);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StackOffset {
    /// A baseline at zero. d3 calls it `none`.
    #[default]
    Zero,
    /// A baseline at zero, with each row scaled to total one.
    Expand,
    /// Positive values stack upward from zero and negative values downward.
    Diverging,
    /// Each row centered on zero.
    Silhouette,
    /// A baseline that keeps the layers' slopes small. Made for streamgraphs.
    Wiggle,
}

/// Stacks rows of numbers into layers, for stacked bars, stacked areas and streamgraphs.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::Stack;
///
/// // One row per month, one column per fruit.
/// let sales = [[3.0, 2.0], [4.0, 1.0], [5.0, 5.0]];
/// let layers = Stack::new().layers(sales);
/// assert_eq!(layers[0], [(0.0, 3.0), (0.0, 4.0), (0.0, 5.0)]);
/// assert_eq!(layers[1], [(3.0, 5.0), (4.0, 5.0), (5.0, 10.0)]);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stack {
    order: StackOrder,
    offset: StackOffset,
}

type Layer = Vec<(f64, f64)>;

impl Stack {
    /// Creates a stack in the given order with its baseline at zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::Stack;
    ///
    /// assert_eq!(Stack::new().layers([[1.0, 2.0]]), [[(0.0, 1.0)], [(1.0, 3.0)]]);
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets which layer goes at the bottom, and which follow.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::{Stack, StackOrder};
    ///
    /// let layers = Stack::new().order(StackOrder::Reverse).layers([[1.0, 2.0]]);
    /// assert_eq!(layers, [[(2.0, 3.0)], [(0.0, 2.0)]]);
    /// ```
    pub fn order(mut self, order: StackOrder) -> Self {
        self.order = order;
        self
    }

    /// Sets where the baseline lies.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::{Stack, StackOffset};
    ///
    /// let layers = Stack::new().offset(StackOffset::Silhouette).layers([[1.0, 3.0]]);
    /// assert_eq!(layers, [[(-2.0, -1.0)], [(-1.0, 2.0)]]);
    /// ```
    pub fn offset(mut self, offset: StackOffset) -> Self {
        self.offset = offset;
        self
    }

    /// Returns one layer per column of `rows`, each with a `(lower, upper)` pair per row.
    ///
    /// The layers come back in column order, whatever the stacking order. A
    /// NaN value adds no height, and its pair has a NaN upper end, so an area
    /// drawn from the layer has a gap there. A row shorter than the longest
    /// one is filled with NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::Stack;
    ///
    /// struct Month { apples: f64, pears: f64 }
    /// let months = [Month { apples: 3.0, pears: 2.0 }, Month { apples: 4.0, pears: 1.0 }];
    /// let layers = Stack::new().layers(months.iter().map(|month| [month.apples, month.pears]));
    /// assert_eq!(layers[1], [(3.0, 5.0), (4.0, 5.0)]);
    /// ```
    pub fn layers(
        &self,
        rows: impl IntoIterator<Item = impl IntoIterator<Item = f64>>,
    ) -> Vec<Vec<(f64, f64)>> {
        let rows: Vec<Vec<f64>> = rows
            .into_iter()
            .map(|row| row.into_iter().collect())
            .collect();
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        let value = |row: &Vec<f64>, column: usize| row.get(column).copied().unwrap_or(f64::NAN);
        let mut layers: Vec<Layer> = (0..columns)
            .map(|column| rows.iter().map(|row| (0.0, value(row, column))).collect())
            .collect();
        let order = ordered(self.order, &layers);
        match self.offset {
            StackOffset::Zero => stack_in_order(&mut layers, &order),
            StackOffset::Expand => expand(&mut layers, &order),
            StackOffset::Diverging => diverge(&mut layers, &order),
            StackOffset::Silhouette => center(&mut layers, &order),
            StackOffset::Wiggle => wiggle(&mut layers, &order),
        }
        layers
    }
}

/// Returns the indexes of `layers`, bottom first.
fn ordered(order: StackOrder, layers: &[Layer]) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..layers.len()).collect();
    let sums = || -> Vec<f64> { layers.iter().map(sum).collect() };
    match order {
        StackOrder::Given => {}
        StackOrder::Reverse => indexes.reverse(),
        StackOrder::Ascending => {
            let sums = sums();
            indexes.sort_by(|&a, &b| sums[a].total_cmp(&sums[b]));
        }
        StackOrder::Descending => {
            let sums = sums();
            indexes.sort_by(|&a, &b| sums[a].total_cmp(&sums[b]));
            indexes.reverse();
        }
        StackOrder::Appearance => indexes.sort_by_key(|&index| peak(&layers[index])),
        StackOrder::InsideOut => {
            let sums = sums();
            indexes.sort_by_key(|&index| peak(&layers[index]));
            let (mut top, mut bottom) = (0.0, 0.0);
            let (mut tops, mut bottoms) = (Vec::new(), Vec::new());
            for index in indexes {
                if top < bottom {
                    top += sums[index];
                    tops.push(index);
                } else {
                    bottom += sums[index];
                    bottoms.push(index);
                }
            }
            bottoms.reverse();
            bottoms.extend(tops);
            return bottoms;
        }
    }
    indexes
}

/// Returns NaN as zero, as JavaScript's `value || 0`.
fn or_zero(value: f64) -> f64 {
    if value.is_nan() { 0.0 } else { value }
}

fn sum(layer: &Layer) -> f64 {
    layer.iter().map(|pair| or_zero(pair.1)).sum()
}

/// Returns the row at which `layer` is highest. The first of equal heights wins.
fn peak(layer: &Layer) -> usize {
    let mut highest = (0, f64::NEG_INFINITY);
    for (row, pair) in layer.iter().enumerate() {
        if pair.1 > highest.1 {
            highest = (row, pair.1);
        }
    }
    highest.0
}

/// Returns the total height of each row.
fn row_totals(layers: &[Layer]) -> Vec<f64> {
    let rows = layers.first().map_or(0, Vec::len);
    (0..rows)
        .map(|row| layers.iter().map(|layer| or_zero(layer[row].1)).sum())
        .collect()
}

/// d3's `offsetNone`: moves each layer onto the one below it. The bottom layer stays where it is.
fn stack_in_order(layers: &mut [Layer], order: &[usize]) {
    for pair in order.windows(2) {
        for row in 0..layers[pair[1]].len() {
            let below = layers[pair[0]][row];
            let base = if below.1.is_nan() { below.0 } else { below.1 };
            let above = &mut layers[pair[1]][row];
            above.0 = base;
            above.1 += base;
        }
    }
}

fn expand(layers: &mut [Layer], order: &[usize]) {
    for (row, total) in row_totals(layers).into_iter().enumerate() {
        if total != 0.0 {
            for layer in layers.iter_mut() {
                layer[row].1 /= total;
            }
        }
    }
    stack_in_order(layers, order);
}

#[expect(
    clippy::needless_range_loop,
    reason = "the row indexes every layer in turn, not one slice"
)]
fn diverge(layers: &mut [Layer], order: &[usize]) {
    let rows = layers.first().map_or(0, Vec::len);
    for row in 0..rows {
        let (mut positive, mut negative) = (0.0, 0.0);
        for &index in order {
            let pair = &mut layers[index][row];
            let height = pair.1 - pair.0;
            if height > 0.0 {
                pair.0 = positive;
                positive += height;
                pair.1 = positive;
            } else if height < 0.0 {
                pair.1 = negative;
                negative += height;
                pair.0 = negative;
            } else {
                *pair = (0.0, height);
            }
        }
    }
}

fn center(layers: &mut [Layer], order: &[usize]) {
    let Some(&bottom) = order.first() else { return };
    for (row, total) in row_totals(layers).into_iter().enumerate() {
        let pair = &mut layers[bottom][row];
        pair.0 = -total / 2.0;
        pair.1 += pair.0;
    }
    stack_in_order(layers, order);
}

fn wiggle(layers: &mut [Layer], order: &[usize]) {
    let Some(&bottom) = order.first() else { return };
    let rows = layers[bottom].len();
    if rows == 0 {
        return;
    }
    let mut baseline = 0.0;
    for row in 1..rows {
        let (mut total, mut weighted_slope) = (0.0, 0.0);
        for (position, &index) in order.iter().enumerate() {
            let height = or_zero(layers[index][row].1);
            let previous = or_zero(layers[index][row - 1].1);
            let mut slope = (height - previous) / 2.0;
            for &below in &order[..position] {
                slope += or_zero(layers[below][row].1) - or_zero(layers[below][row - 1].1);
            }
            total += height;
            weighted_slope += slope * height;
        }
        let pair = &mut layers[bottom][row - 1];
        pair.0 = baseline;
        pair.1 += baseline;
        if total != 0.0 {
            baseline -= weighted_slope / total;
        }
    }
    let pair = &mut layers[bottom][rows - 1];
    pair.0 = baseline;
    pair.1 += baseline;
    stack_in_order(layers, order);
}

/// The order tests are ported from d3-shape v3.2.1 `test/order/*-test.js`.
#[cfg(test)]
mod tests {
    use super::*;

    const NAN: f64 = f64::NAN;

    fn order_of<const N: usize>(order: StackOrder, heights: &[[f64; N]]) -> Vec<usize> {
        let layers: Vec<Layer> = heights
            .iter()
            .map(|layer| layer.iter().map(|height| (0.0, *height)).collect())
            .collect();
        ordered(order, &layers)
    }

    #[test]
    fn given_counts_up_and_reverse_counts_down() {
        let layers = [[0.0]; 4];
        assert_eq!(order_of(StackOrder::Given, &layers), [0, 1, 2, 3]);
        assert_eq!(order_of(StackOrder::Reverse, &layers), [3, 2, 1, 0]);
    }

    #[test]
    fn appearance_orders_by_peak() {
        let layers = [[0.0, 0.0, 1.0], [3.0, 2.0, 0.0], [0.0, 4.0, 0.0]];
        assert_eq!(order_of(StackOrder::Appearance, &layers), [1, 2, 0]);
        let layers = [[NAN, NAN, 1.0], [3.0, 2.0, NAN], [NAN, 4.0, NAN]];
        assert_eq!(order_of(StackOrder::Appearance, &layers), [1, 2, 0]);
    }

    #[test]
    fn ascending_orders_by_sum() {
        let layers = [[1.0, 2.0, 3.0], [2.0, 3.0, 4.0], [0.0, 1.0, 2.0]];
        assert_eq!(order_of(StackOrder::Ascending, &layers), [2, 0, 1]);
        let layers = [
            [1.0, 2.0, NAN, 3.0],
            [2.0, 3.0, NAN, 4.0],
            [0.0, 1.0, NAN, 2.0],
        ];
        assert_eq!(order_of(StackOrder::Ascending, &layers), [2, 0, 1]);
    }

    #[test]
    fn descending_orders_by_sum() {
        let layers = [[1.0, 2.0, 3.0], [2.0, 3.0, 4.0], [0.0, 1.0, 2.0]];
        assert_eq!(order_of(StackOrder::Descending, &layers), [1, 0, 2]);
        let layers = [
            [1.0, 2.0, 3.0, NAN],
            [2.0, 3.0, 4.0, NAN],
            [0.0, 1.0, 2.0, NAN],
        ];
        assert_eq!(order_of(StackOrder::Descending, &layers), [1, 0, 2]);
    }

    #[test]
    fn inside_out_orders_by_appearance_from_the_middle() {
        let layers = [
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 0.0],
            [0.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            [7.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        ];
        assert_eq!(
            order_of(StackOrder::InsideOut, &layers),
            [2, 3, 6, 5, 4, 1, 0]
        );
        let layers = [
            [0.0, NAN, 0.0, 0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, NAN, 0.0, 0.0, 2.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 4.0, NAN, 0.0, 0.0],
            [0.0, 0.0, 5.0, 0.0, 0.0, NAN, 0.0],
            [NAN, 6.0, 0.0, NAN, 0.0, 0.0, 0.0],
            [7.0, NAN, 0.0, 0.0, 0.0, 0.0, 0.0],
        ];
        assert_eq!(
            order_of(StackOrder::InsideOut, &layers),
            [2, 3, 6, 5, 4, 1, 0]
        );
    }

    #[test]
    fn rows_of_unequal_length_are_filled_with_nan() {
        let layers = Stack::new().layers([vec![1.0, 2.0], vec![3.0]]);
        assert_eq!(layers[0], [(0.0, 1.0), (0.0, 3.0)]);
        assert_eq!(layers[1][0], (1.0, 3.0));
        assert_eq!(layers[1][1].0, 3.0);
        assert!(layers[1][1].1.is_nan());
    }

    #[test]
    fn no_rows_give_no_layers() {
        for offset in [
            StackOffset::Zero,
            StackOffset::Expand,
            StackOffset::Diverging,
            StackOffset::Silhouette,
            StackOffset::Wiggle,
        ] {
            let stack = Stack::new().offset(offset);
            assert!(stack.layers(Vec::<Vec<f64>>::new()).is_empty());
            assert!(stack.layers([Vec::<f64>::new()]).is_empty());
        }
    }
}
