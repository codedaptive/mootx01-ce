use std::fmt;

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HTTPHeadRefusal {
    MissingTerminator,
    NotUTF8,
    BareLF,
    BareCR,
    ShortRequestLine,
    ObsFold,
    InvalidFieldName,
    InvalidContentLength,
    DifferingContentLength,
}

impl fmt::Display for HTTPHeadRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            HTTPHeadRefusal::MissingTerminator => "missingTerminator",
            HTTPHeadRefusal::NotUTF8 => "notUTF8",
            HTTPHeadRefusal::BareLF => "bareLF",
            HTTPHeadRefusal::BareCR => "bareCR",
            HTTPHeadRefusal::ShortRequestLine => "shortRequestLine",
            HTTPHeadRefusal::ObsFold => "obsFold",
            HTTPHeadRefusal::InvalidFieldName => "invalidFieldName",
            HTTPHeadRefusal::InvalidContentLength => "invalidContentLength",
            HTTPHeadRefusal::DifferingContentLength => "differingContentLength",
        })
    }
}

impl std::error::Error for HTTPHeadRefusal {}
