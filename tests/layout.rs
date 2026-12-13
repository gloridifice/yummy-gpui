use gpui_kit::base::PANEL_MIN_SIZE;
use yummy_gpui::Workspace;

#[test]
fn restore_preserves_sidebar_proportions_without_crowding_the_center() {
    let min = f32::from(PANEL_MIN_SIZE);
    let preferred = [min + 100., min + 200.];
    let reserve = 400.;
    let width = reserve + min * 2.;
    assert_eq!(
        Workspace::fit_sidebars(width + 500., reserve, preferred),
        preferred
    );
    assert_eq!(
        Workspace::fit_sidebars(width + 150., reserve, preferred),
        [min + 50., min + 100.]
    );
    assert_eq!(
        Workspace::fit_sidebars(width - 1., reserve, preferred),
        [min, min]
    );
}
