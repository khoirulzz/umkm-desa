use pasar_contracts::QuoteRequest;
use pasar_domain::{MAX_LINES, MAX_QUANTITY};

pub fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

pub fn normalize_quote(request: &mut QuoteRequest) -> bool {
    if !valid_id(&request.store_id)
        || !(1..=MAX_LINES).contains(&request.items.len())
        || !matches!(
            (request.fulfillment.as_str(), request.area_id.as_deref()),
            ("pickup", None) | ("delivery", Some(_))
        )
        || request.area_id.as_deref().is_some_and(|id| !valid_id(id))
        || request
            .items
            .iter()
            .any(|item| !valid_id(&item.variant_id) || !(1..=MAX_QUANTITY).contains(&item.quantity))
    {
        return false;
    }
    request
        .items
        .sort_unstable_by(|a, b| a.variant_id.cmp(&b.variant_id));
    request
        .items
        .windows(2)
        .all(|pair| pair[0].variant_id != pair[1].variant_id)
}

pub fn valid_phone(phone: &str) -> bool {
    let digits = phone.strip_prefix('+').unwrap_or(phone);
    (8..=16).contains(&digits.len()) && digits.bytes().all(|digit| digit.is_ascii_digit())
}
