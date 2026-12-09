//! Where Orbit puts each destination and profile on its disk, in logical pixels at normal size.

use std::ops::Range;

use crate::Listed;

pub const MOST: usize = 9;
pub const DISK: f32 = 420.0;
pub const CENTRE: f32 = DISK / 2.0;
pub const RING: f32 = 120.0;
pub const OUTER: f32 = 181.0;
pub const STEP: f32 = 14.0;
pub const GAP: f32 = 6.0;
pub const BAR_GAP: f32 = 12.0;
pub const BAR: f32 = 40.0;
pub const HEIGHT: f32 = DISK + BAR_GAP + BAR;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub row: usize,
    pub lead: usize,
    pub degrees_from_top: f32,
    pub radius: f32,
    pub x: f32,
    pub y: f32,
    pub more: usize,
}

impl Spot {
    #[must_use]
    pub fn is_destination(&self) -> bool {
        self.more == 0 && self.row == self.lead
    }
}

/// Ungrouped, each row is a destination of its own, as is every profile of a lone browser.
#[must_use]
pub fn firsts(rows: &[Listed], grouped: bool) -> Vec<bool> {
    rows.iter()
        .map(|row| !grouped || row.only_browser || row.first_of_group)
        .collect()
}

#[must_use]
pub fn groups(firsts: &[bool]) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::new();
    for (at, &first) in firsts.iter().enumerate() {
        match out.last_mut() {
            Some(group) if !first => group.end = at + 1,
            _ => out.push(at..at + 1),
        }
    }
    out
}

#[must_use]
pub fn destinations(firsts: &[bool]) -> usize {
    groups(firsts).len()
}

#[must_use]
pub fn fits(firsts: &[bool]) -> bool {
    (1..=MOST).contains(&destinations(firsts))
}

#[must_use]
pub fn sector(count: usize) -> f32 {
    360.0 / count.max(1) as f32
}

#[must_use]
pub fn room(sector: f32) -> usize {
    let fits = ((sector - GAP) / STEP).floor();
    if fits < 1.0 { 1 } else { fits as usize }
}

#[must_use]
pub fn point(degrees_from_top: f32, radius: f32) -> (f32, f32) {
    let (sin, cos) = degrees_from_top.to_radians().sin_cos();
    (CENTRE + radius * sin, CENTRE - radius * cos)
}

fn spot(row: usize, lead: usize, degrees_from_top: f32, radius: f32, more: usize) -> Spot {
    let (x, y) = point(degrees_from_top, radius);
    Spot {
        row,
        lead,
        degrees_from_top,
        radius,
        x,
        y,
        more,
    }
}

#[must_use]
pub fn layout(firsts: &[bool]) -> Vec<Spot> {
    let groups = groups(firsts);
    if groups.len() > MOST {
        return Vec::new();
    }
    let wide = sector(groups.len());
    let room = room(wide);
    let mut out = Vec::with_capacity(firsts.len());
    for (at, group) in groups.into_iter().enumerate() {
        let lead = group.start;
        let centre = at as f32 * wide;
        out.push(spot(lead, lead, centre, RING, 0));
        let others = group.len() - 1;
        let shown = if others <= room { others } else { room - 1 };
        let rest = others - shown;
        let places = shown + usize::from(rest > 0);
        let first = centre - (places as f32 - 1.0) / 2.0 * STEP;
        for place in 0..shown {
            out.push(spot(
                lead + 1 + place,
                lead,
                first + place as f32 * STEP,
                OUTER,
                0,
            ));
        }
        if rest > 0 {
            out.push(spot(lead, lead, first + shown as f32 * STEP, OUTER, rest));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    fn shape(sizes: &[usize]) -> Vec<bool> {
        sizes
            .iter()
            .flat_map(|&size| (0..size).map(|at| at == 0))
            .collect()
    }

    fn outer(spots: &[Spot]) -> Vec<&Spot> {
        spots.iter().filter(|s| s.radius == OUTER).collect()
    }

    #[test]
    fn no_rows_make_no_groups() {
        assert!(groups(&[]).is_empty());
    }

    #[test]
    fn every_first_row_is_its_own_group() {
        assert_eq!(groups(&[true, true, true]), vec![0..1, 1..2, 2..3]);
    }

    #[test]
    fn rows_after_a_first_join_its_group() {
        assert_eq!(groups(&[true, false, false, true, false]), vec![0..3, 3..5]);
    }

    #[test]
    fn a_stray_leading_other_starts_its_own_group() {
        assert_eq!(groups(&[false, false, true, false]), vec![0..2, 2..4]);
    }

    #[test]
    fn fits_between_one_and_nine_destinations() {
        assert!(!fits(&[]));
        assert!(fits(&shape(&[1])));
        assert!(fits(&shape(&[1; 9])));
        assert!(!fits(&shape(&[1; 10])));
    }

    #[test]
    fn fits_counts_destinations_not_rows() {
        let firsts = shape(&[4, 4, 4]);
        assert_eq!(firsts.len(), 12);
        assert_eq!(destinations(&firsts), 3);
        assert!(fits(&firsts));
    }

    #[test]
    fn sector_splits_the_circle_evenly() {
        assert!(close(sector(1), 360.0));
        assert!(close(sector(9), 40.0));
        assert!(close(sector(0), 360.0));
    }

    #[test]
    fn room_for_a_full_circle_and_for_nine_destinations() {
        assert_eq!(room(360.0), 25);
        assert_eq!(room(sector(9)), 2);
    }

    #[test]
    fn room_for_two_to_nine_destinations() {
        let expected = [12, 8, 6, 4, 3, 3, 2, 2];
        for (count, want) in (2..=MOST).zip(expected) {
            assert_eq!(room(sector(count)), want, "{count} destinations");
        }
    }

    #[test]
    fn room_is_never_zero() {
        assert_eq!(room(0.0), 1);
        assert_eq!(room(GAP), 1);
        assert_eq!(room(3.0), 1);
    }

    #[test]
    fn point_at_the_top_is_above_the_centre() {
        let (x, y) = point(0.0, RING);
        assert!(close(x, 210.0));
        assert!(close(y, 90.0));
    }

    #[test]
    fn point_goes_clockwise() {
        let (x, y) = point(90.0, RING);
        assert!(close(x, CENTRE + RING));
        assert!(close(y, CENTRE));
        let (x, y) = point(180.0, RING);
        assert!(close(x, CENTRE));
        assert!(close(y, CENTRE + RING));
    }

    #[test]
    fn a_lone_destination_sits_at_the_top() {
        let spots = layout(&[true]);
        assert_eq!(spots.len(), 1);
        let only = spots[0];
        assert!(only.is_destination());
        assert!(close(only.degrees_from_top, 0.0));
        assert!(close(only.radius, RING));
        assert!(close(only.x, 210.0));
        assert!(close(only.y, 90.0));
    }

    #[test]
    fn nine_destinations_are_spread_forty_degrees_apart() {
        let spots = layout(&[true; 9]);
        assert_eq!(spots.len(), 9);
        for (at, spot) in spots.iter().enumerate() {
            assert!(close(spot.degrees_from_top, at as f32 * 40.0));
            assert!(close(spot.radius, RING));
            assert!(spot.is_destination());
            assert_eq!(spot.row, at);
        }
    }

    #[test]
    fn more_than_nine_destinations_lay_out_nothing() {
        assert!(layout(&[true; 10]).is_empty());
    }

    #[test]
    fn no_rows_lay_out_nothing() {
        assert!(layout(&[]).is_empty());
    }

    #[test]
    fn profiles_are_centred_on_their_destination_and_spaced_a_step() {
        let spots = layout(&shape(&[4, 1, 1]));
        let lead = &spots[0];
        let around: Vec<_> = spots
            .iter()
            .filter(|s| s.lead == 0 && s.radius == OUTER)
            .collect();
        assert_eq!(around.len(), 3);
        let mean = around.iter().map(|s| s.degrees_from_top).sum::<f32>() / 3.0;
        assert!(close(mean, lead.degrees_from_top));
        for pair in around.windows(2) {
            assert!(close(
                pair[1].degrees_from_top - pair[0].degrees_from_top,
                STEP
            ));
        }
    }

    #[test]
    fn profile_rows_follow_their_destination_row() {
        let spots = layout(&shape(&[1, 3, 2]));
        let rows: Vec<_> = spots.iter().map(|s| (s.row, s.lead)).collect();
        assert_eq!(rows, vec![(0, 0), (1, 1), (2, 1), (3, 1), (4, 4), (5, 4)]);
        assert!(spots.iter().all(|s| s.more == 0));
    }

    #[test]
    fn too_many_profiles_end_in_a_more_spot() {
        let spots = layout(&shape(&[6, 1, 1, 1, 1, 1, 1, 1, 1]));
        assert_eq!(spots.len(), 11);
        let mine: Vec<_> = spots.iter().filter(|s| s.lead == 0).collect();
        assert_eq!(mine.len(), 3);
        assert!(mine[0].is_destination());
        assert_eq!((mine[1].row, mine[1].more), (1, 0));
        let more = mine[2];
        assert_eq!((more.row, more.more), (0, 4));
        assert!(!more.is_destination());
        assert!(close(more.radius, OUTER));
        assert!(close(
            more.degrees_from_top - mine[1].degrees_from_top,
            STEP
        ));
    }

    #[test]
    fn profiles_that_fit_exactly_show_no_more_spot() {
        let spots = layout(&shape(&[3, 1, 1, 1, 1, 1, 1, 1, 1]));
        assert_eq!(spots.len(), 11);
        assert!(spots.iter().all(|s| s.more == 0));
    }

    #[test]
    fn neighbouring_groups_never_crowd_each_other() {
        let spots = layout(&shape(&[9; 9]));
        let ring = outer(&spots);
        for a in &ring {
            for b in ring.iter().filter(|b| b.lead != a.lead) {
                let apart = (a.degrees_from_top - b.degrees_from_top).abs();
                let apart = apart.min(360.0 - apart);
                assert!(apart >= GAP, "{apart} degrees between {a:?} and {b:?}");
            }
        }
    }

    #[test]
    fn every_spot_lies_inside_the_disk() {
        for sizes in [vec![9; 9], vec![1; 9], vec![30], vec![2, 5, 1]] {
            for spot in layout(&shape(&sizes)) {
                assert!((0.0..=DISK).contains(&spot.x), "{spot:?}");
                assert!((0.0..=DISK).contains(&spot.y), "{spot:?}");
                if spot.radius == RING {
                    assert!(spot.x - 34.0 >= 0.0 && spot.x + 34.0 <= DISK);
                    assert!(spot.y - 34.0 >= 0.0 && spot.y + 34.0 <= DISK);
                }
            }
        }
    }

    #[test]
    fn height_adds_the_bar_below_the_disk() {
        assert!(close(HEIGHT, DISK + BAR_GAP + BAR));
    }

    fn listed(first_of_group: bool, only_browser: bool) -> Listed {
        Listed {
            first_of_group,
            only_browser,
            ..Listed::default()
        }
    }

    #[test]
    fn grouped_rows_follow_their_first_of_group() {
        let rows = [
            listed(true, false),
            listed(false, false),
            listed(true, false),
        ];
        assert_eq!(firsts(&rows, true), [true, false, true]);
    }

    #[test]
    fn ungrouped_rows_are_each_a_destination() {
        let rows = [
            listed(true, false),
            listed(false, false),
            listed(false, false),
        ];
        assert_eq!(firsts(&rows, false), [true, true, true]);
    }

    #[test]
    fn a_lone_browser_with_many_profiles_falls_out_of_orbit() {
        let rows: Vec<Listed> = (0..12).map(|at| listed(at == 0, true)).collect();
        assert_eq!(destinations(&firsts(&rows, true)), 12);
        assert!(!fits(&firsts(&rows, true)));
    }
}
