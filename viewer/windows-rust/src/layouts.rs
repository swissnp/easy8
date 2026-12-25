//! Flexible square, non-square, asymmetric featured, and custom `Cols x Rows` grid layouts.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridCell {
    pub row: usize,
    pub col: usize,
    pub row_span: usize,
    pub col_span: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridLayoutSpec {
    pub key: String,
    pub label: String,
    pub rows: usize,
    pub cols: usize,
    pub cells: Vec<GridCell>,
}

impl GridLayoutSpec {
    pub fn count(&self) -> usize {
        self.cells.len()
    }
}

pub fn make_rect_layout(
    cols: usize,
    rows: usize,
    key: Option<&str>,
    label: Option<&str>,
) -> GridLayoutSpec {
    let c = cols.clamp(1, 8);
    let r = rows.clamp(1, 8);
    let mut cells = Vec::with_capacity(c * r);
    for ri in 0..r {
        for ci in 0..c {
            cells.push(GridCell {
                row: ri,
                col: ci,
                row_span: 1,
                col_span: 1,
            });
        }
    }
    GridLayoutSpec {
        key: key.map(str::to_string).unwrap_or_else(|| format!("{c}x{r}")),
        label: label
            .map(str::to_string)
            .unwrap_or_else(|| format!("{c}×{r} ({})", c * r)),
        rows: r,
        cols: c,
        cells,
    }
}

fn c(row: usize, col: usize, row_span: usize, col_span: usize) -> GridCell {
    GridCell {
        row,
        col,
        row_span,
        col_span,
    }
}

pub fn all_presets() -> Vec<GridLayoutSpec> {
    vec![
        make_rect_layout(1, 1, Some("1x1"), Some("1×1 (1)")),
        make_rect_layout(2, 1, Some("2x1"), Some("2×1 (2 side-by-side)")),
        make_rect_layout(2, 2, Some("2x2"), Some("2×2 (4)")),
        make_rect_layout(3, 2, Some("3x2"), Some("3×2 (6 grid)")),
        GridLayoutSpec {
            key: "1+5".into(),
            label: "1+5 (6 featured)".into(),
            rows: 3,
            cols: 3,
            cells: vec![
                c(0, 0, 2, 2),
                c(0, 2, 1, 1),
                c(1, 2, 1, 1),
                c(2, 0, 1, 1),
                c(2, 1, 1, 1),
                c(2, 2, 1, 1),
            ],
        },
        make_rect_layout(4, 2, Some("4x2"), Some("4×2 (8 grid)")),
        GridLayoutSpec {
            key: "1+7".into(),
            label: "1+7 (8 featured)".into(),
            rows: 4,
            cols: 4,
            cells: vec![
                c(0, 0, 3, 3),
                c(0, 3, 1, 1),
                c(1, 3, 1, 1),
                c(2, 3, 1, 1),
                c(3, 0, 1, 1),
                c(3, 1, 1, 1),
                c(3, 2, 1, 1),
                c(3, 3, 1, 1),
            ],
        },
        make_rect_layout(3, 3, Some("3x3"), Some("3×3 (9)")),
        make_rect_layout(4, 3, Some("4x3"), Some("4×3 (12 widescreen)")),
        make_rect_layout(3, 4, Some("3x4"), Some("3×4 (12 tall)")),
        GridLayoutSpec {
            key: "1+11".into(),
            label: "1+11 (12 featured)".into(),
            rows: 3,
            cols: 5,
            cells: vec![
                c(0, 0, 2, 2),
                c(0, 2, 1, 1),
                c(0, 3, 1, 1),
                c(0, 4, 1, 1),
                c(1, 2, 1, 1),
                c(1, 3, 1, 1),
                c(1, 4, 1, 1),
                c(2, 0, 1, 1),
                c(2, 1, 1, 1),
                c(2, 2, 1, 1),
                c(2, 3, 1, 1),
                c(2, 4, 1, 1),
            ],
        },
        GridLayoutSpec {
            key: "1+12".into(),
            label: "1+12 (13 featured)".into(),
            rows: 4,
            cols: 4,
            cells: vec![
                c(0, 0, 2, 2),
                c(0, 2, 1, 1),
                c(0, 3, 1, 1),
                c(1, 2, 1, 1),
                c(1, 3, 1, 1),
                c(2, 0, 1, 1),
                c(2, 1, 1, 1),
                c(2, 2, 1, 1),
                c(2, 3, 1, 1),
                c(3, 0, 1, 1),
                c(3, 1, 1, 1),
                c(3, 2, 1, 1),
                c(3, 3, 1, 1),
            ],
        },
        make_rect_layout(4, 4, Some("4x4"), Some("4×4 (16)")),
        make_rect_layout(5, 4, Some("5x4"), Some("5×4 (20)")),
        make_rect_layout(5, 5, Some("5x5"), Some("5×5 (25)")),
    ]
}

pub fn resolve_layout(key: &str) -> GridLayoutSpec {
    let raw = key.trim().to_ascii_lowercase().replace('×', "x");
    let mapped = match raw.as_str() {
        "1" => "1x1",
        "2" => "2x1",
        "4" => "2x2",
        "6" => "3x2",
        "8" => "4x2",
        "9" => "3x3",
        "12" => "4x3",
        "13" => "1+12",
        "16" => "4x4",
        "20" => "5x4",
        "25" => "5x5",
        other => other,
    };

    let presets = all_presets();
    if let Some(found) = presets.into_iter().find(|p| p.key == mapped) {
        return found;
    }

    if let Some((cs, rs)) = mapped.split_once('x') {
        if let (Ok(cols), Ok(rows)) = (cs.parse::<usize>(), rs.parse::<usize>()) {
            if (1..=8).contains(&cols) && (1..=8).contains(&rows) {
                return make_rect_layout(cols, rows, None, None);
            }
        }
    }

    make_rect_layout(2, 2, Some("2x2"), Some("2×2 (4)"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_presets_cover_rectangle_without_gaps_or_overlaps() {
        for spec in all_presets() {
            let mut covered = vec![vec![0usize; spec.cols]; spec.rows];
            for cell in &spec.cells {
                assert!(cell.row + cell.row_span <= spec.rows, "{} row overflow", spec.key);
                assert!(cell.col + cell.col_span <= spec.cols, "{} col overflow", spec.key);
                for r in cell.row..(cell.row + cell.row_span) {
                    for col in cell.col..(cell.col + cell.col_span) {
                        covered[r][col] += 1;
                    }
                }
            }
            for r in 0..spec.rows {
                for col in 0..spec.cols {
                    assert_eq!(
                        covered[r][col], 1,
                        "preset {} cell ({r},{col}) coverage = {}",
                        spec.key, covered[r][col]
                    );
                }
            }
        }
    }

    #[test]
    fn resolve_legacy_non_square_and_custom_layouts() {
        assert_eq!(resolve_layout("12").key, "4x3");
        assert_eq!(resolve_layout("12").count(), 12);
        assert_eq!(resolve_layout("3x4").count(), 12);
        assert_eq!(resolve_layout("1+11").count(), 12);
        assert_eq!(resolve_layout("1+12").count(), 13);
        assert_eq!(resolve_layout("6x3").count(), 18);
        assert_eq!(resolve_layout("6×3").cols, 6);
        assert_eq!(resolve_layout("6×3").rows, 3);
        assert_eq!(resolve_layout("invalid").key, "2x2");
    }
}
