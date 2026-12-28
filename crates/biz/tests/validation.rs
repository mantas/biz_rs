mod common;

use biz::{Configuration, DayOfWeek, Error, Hours, validation};

#[test]
fn passes_a_valid_configuration() {
    let configuration = Configuration::builder()
        .hours(DayOfWeek::Mon, [("09:00", "17:00")])
        .configuration()
        .unwrap();

    assert_eq!(validation::perform(&configuration), Ok(()));
}

#[test]
fn rejects_missing_hours() {
    let error = Configuration::builder()
        .set_hours(Hours::new())
        .configuration()
        .unwrap_err();

    assert_eq!(error, Error::Configuration("hours not provided".into()));
}

#[test]
fn rejects_nonsensical_hours() {
    let error = Configuration::builder()
        .hours(DayOfWeek::Mon, [("09:00", "09:00")])
        .configuration()
        .unwrap_err();

    assert_eq!(
        error,
        Error::Configuration("nonsensical hours provided".into())
    );

    let backwards = Configuration::builder()
        .hours(DayOfWeek::Mon, [("17:00", "09:00")])
        .configuration()
        .unwrap_err();

    assert_eq!(
        backwards,
        Error::Configuration("nonsensical hours provided".into())
    );
}

#[test]
fn rejects_a_day_without_hours() {
    let error = Configuration::builder()
        .hours(DayOfWeek::Mon, Vec::<(String, String)>::new())
        .configuration()
        .unwrap_err();

    assert_eq!(error, Error::Configuration("hours not provided".into()));
}

#[test]
fn errors_display_their_message() {
    assert_eq!(
        Error::Configuration("hours not provided".into()).to_string(),
        "configuration error: hours not provided"
    );
    assert_eq!(
        Error::Argument("negative scalar".into()).to_string(),
        "argument error: negative scalar"
    );
}
