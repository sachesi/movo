use super::CardMetrics;

#[test]
fn narrow_two_column_grid_fits_minimum_window_width() {
    let narrow = CardMetrics::for_layout(true);
    let two_col_width = 2.0 * narrow.card_outer_width() + narrow.gap_x + 2.0 * narrow.margin_x;
    assert!(
        two_col_width <= 360.0,
        "narrow two-column poster grid ({two_col_width} px) overflows 360 px minimum width"
    );
}
