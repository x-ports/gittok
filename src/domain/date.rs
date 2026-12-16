use anyhow::{Result, anyhow, bail};

pub fn today() -> time::Date {
    time::OffsetDateTime::now_utc().date()
}

pub fn parse_date(value: &str) -> Result<time::Date> {
    let bytes = value.as_bytes();
    let shape_ok = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit());
    if !shape_ok {
        bail!("invalid date '{value}' (expected YYYY-MM-DD)");
    }
    let year: i32 = value[0..4]
        .parse()
        .map_err(|_| anyhow!("invalid year in '{value}'"))?;
    let month_number: u8 = value[5..7]
        .parse()
        .map_err(|_| anyhow!("invalid month in '{value}'"))?;
    let day: u8 = value[8..10]
        .parse()
        .map_err(|_| anyhow!("invalid day in '{value}'"))?;
    let month =
        time::Month::try_from(month_number).map_err(|_| anyhow!("invalid month in '{value}'"))?;
    time::Date::from_calendar_date(year, month, day)
        .map_err(|_| anyhow!("invalid calendar date '{value}'"))
}

pub fn validate_expiry(value: &str, today: time::Date) -> Result<()> {
    let date = parse_date(value)?;
    if date < today {
        bail!("expiry date {value} is already in the past");
    }
    Ok(())
}
