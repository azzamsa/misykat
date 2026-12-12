use jiff::{self, ZonedDateTime, civil};

pub fn now() -> jiff::ZonedDateTime {
    ZonedDateTime::now()
}

pub fn today() -> civil::Date {
    ZonedDateTime::now().date()
}
