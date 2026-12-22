use chrono::NaiveDate;

pub fn day_label(date: NaiveDate) -> String {
    date.format("%a %d %b").to_string()
}
