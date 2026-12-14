#[derive(
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Eq,
    Clone,
    Copy,
    derive_more::Debug,
    strum::Display,
    strum::EnumIter,
    Default,
)]
pub enum CurrencySymbol {
    #[default]
    #[debug("R (ZAR)")]
    #[strum(to_string = "R")]
    SouthAfricanRand,
    #[debug("$ (USD)")]
    #[strum(to_string = "$")]
    UnitedStatesDollar,
    #[debug("€ (EUR)")]
    #[strum(to_string = "€")]
    Euro,
    #[debug("£ (GBP)")]
    #[strum(to_string = "£")]
    BritishPoundSterling,
    #[debug("¥ (JPY)")]
    #[strum(to_string = "¥")]
    JapaneseYen,
    #[debug("₹ (INR)")]
    #[strum(to_string = "₹")]
    IndianRupee,
}

#[derive(serde::Serialize, serde::Deserialize, smart_default::SmartDefault)]
pub struct CurrencyFormatting {
    pub symbol: CurrencySymbol,
    #[default = 2]
    pub decimal_places: usize,
}

pub trait CurrencyFormat {
    fn as_currency(&self, format: &CurrencyFormatting) -> String;
}

impl CurrencyFormat for f64 {
    fn as_currency(&self, format: &CurrencyFormatting) -> String {
        let places = format.decimal_places;
        let body = format!("{:.places$}", self.abs());

        let is_zero = body.chars().all(|c| c == '0' || c == '.');
        let sign = if self.is_sign_negative() && !is_zero {
            "-"
        } else {
            ""
        };

        format!("{sign}{} {body}", format.symbol)
    }
}
