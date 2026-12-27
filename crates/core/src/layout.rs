//! Where the dots stand. One dot is one country; its place along the scale is exact, only the other direction is free.

/// Offsets that keep circles of radius `r` apart. Values and offsets are in the units of the scale.
/// When the pile is higher than `limit`, all offsets shrink and circles begin to overlap.
pub fn swarm(values: &[f64], r: f64, limit: f64) -> Vec<f64> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    let mut out = vec![0.0; values.len()];
    let mut placed: Vec<usize> = Vec::with_capacity(values.len());
    for i in order {
        let near: Vec<(f64, f64)> = placed
            .iter()
            .rev()
            .take_while(|&&j| values[i] - values[j] < 2.0 * r)
            .map(|&j| (values[i] - values[j], out[j]))
            .collect();
        // Free places touch a neighbour from above or below; the closest to the middle wins.
        let mut spots = vec![0.0];
        for (dx, y) in &near {
            let dy = (4.0 * r * r - dx * dx).max(0.0).sqrt() + 1e-9;
            spots.extend([y - dy, y + dy]);
        }
        out[i] = spots
            .into_iter()
            .filter(|s| near.iter().all(|(dx, y)| dx.hypot(s - y) >= 2.0 * r))
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(0.0);
        placed.push(i);
    }
    let widest = out.iter().fold(0.0, |a: f64, b| a.max(b.abs()));
    if widest > limit {
        out.iter_mut().for_each(|y| *y *= limit / widest);
    }
    out
}
