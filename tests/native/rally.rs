//! #122: the owner saw the free Rally's rows unevenly spaced, at y = 644, 733, 794, 883 and
//! 943. Alberto Bayo offers placing 0 to 4 Guerrillas in Sierra Maestra.
use super::*;

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan"]
fn native_free_rally_lists_zero_to_four_at_one_pitch() {
    let mut app = available_forces::unlaunched("free-rally-", "issue-122");
    let mut play = cuba_libre_unfolded::save::Session::create_seeded(&app.save, 2).unwrap();
    submit_setup(
        &mut play,
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
            "event:unshaded",
            "rally:beneficiary:26july",
        ],
    );
    drop(play);
    app.launch_size("3840x2160");
    let shown = app.point("space:sierra-maestra");
    let tops: Vec<f64> = (0..=4)
        .map(|count| {
            let row = format!("option:rally:sierra-maestra:place:{count}-label");
            choice_part(&shown, &row)["bounds"][1].as_f64().unwrap()
        })
        .collect();
    // The Atlas pitch is 97.2 of 6144, so 60.75 here, and text bounds are whole pixels.
    for pair in tops.windows(2) {
        assert!((pair[1] - pair[0] - 60.75).abs() <= 1., "{tops:?}");
    }
    app.capture("rows");
    app.quit();
}
