use serde::Serialize;

/// The customer's browser data, which the card issuer uses for its 3DS check.
///
/// Every field but the IP address is required, so the struct is built as a literal:
///
/// ```
/// use netipar_simplepay::BrowserData;
///
/// let browser = BrowserData {
///     accept: "text/html".to_owned(),
///     agent: "Mozilla/5.0".to_owned(),
///     ip: Some("203.0.113.10".to_owned()),
///     java_enabled: false,
///     language: "hu-HU".to_owned(),
///     color_depth: 24,
///     screen_height: 1080,
///     screen_width: 1920,
///     time_zone: -120,
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BrowserData {
    /// The `Accept` header of the customer's request.
    pub accept: String,

    /// The `User-Agent` header of the customer's request.
    pub agent: String,

    /// The customer's IP address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,

    /// Whether Java is enabled in the browser, sent as `java`.
    #[serde(rename = "java")]
    pub java_enabled: bool,

    /// The browser's language, such as `hu-HU`, sent as `lang`.
    #[serde(rename = "lang")]
    pub language: String,

    /// The colour depth of the screen in bits, sent as `color`.
    #[serde(rename = "color")]
    pub color_depth: u32,

    /// The height of the screen in pixels, sent as `height`.
    #[serde(rename = "height")]
    pub screen_height: u32,

    /// The width of the screen in pixels, sent as `width`.
    #[serde(rename = "width")]
    pub screen_width: u32,

    /// The browser's time zone offset in minutes, sent as `tz`.
    #[serde(rename = "tz")]
    pub time_zone: i32,
}
