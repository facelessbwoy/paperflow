use std::{fmt, path::PathBuf};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl BoundingBox {
    pub(crate) fn union(self, other: Self) -> Self {
        Self {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }
    pub(crate) fn center_y(self) -> f64 {
        (self.y0 + self.y1) / 2.0
    }
    pub(crate) fn width(self) -> f64 {
        (self.x1 - self.x0).max(0.0)
    }
    pub(crate) fn height(self) -> f64 {
        (self.y1 - self.y0).max(0.0)
    }
    pub(crate) fn area(self) -> f64 {
        self.width() * self.height()
    }
    pub(crate) fn intersection(self, other: Self) -> Option<Self> {
        let bbox = Self {
            x0: self.x0.max(other.x0),
            y0: self.y0.max(other.y0),
            x1: self.x1.min(other.x1),
            y1: self.y1.min(other.y1),
        };
        (bbox.x1 > bbox.x0 && bbox.y1 > bbox.y0).then_some(bbox)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextSpan {
    pub text: String,
    pub bbox: BoundingBox,
    pub font_name: String,
    pub font_size: f64,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextLine {
    pub text: String,
    pub bbox: BoundingBox,
    pub spans: Vec<TextSpan>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingLevel {
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
}
impl HeadingLevel {
    pub(crate) fn markdown(self) -> &'static str {
        match self {
            Self::H1 => "#",
            Self::H2 => "##",
            Self::H3 => "###",
            Self::H4 => "####",
            Self::H5 => "#####",
            Self::H6 => "######",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextBlock {
    pub text: String,
    pub bbox: BoundingBox,
    pub lines: Vec<TextLine>,
    pub heading: Option<HeadingLevel>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DocumentPage {
    pub page_number: usize,
    pub spans: Vec<TextSpan>,
    pub lines: Vec<TextLine>,
    pub blocks: Vec<TextBlock>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub pages: Vec<DocumentPage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WarningCode {
    AmbiguousReadingOrder,
    PossibleHeaderFooter,
    TableFallback,
    ImageExtractionFailed,
    AssetWriteFailed,
    CaptionUncertain,
    LikelyScannedPage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionWarning {
    pub code: WarningCode,
    pub page_number: Option<usize>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableCell {
    pub text: Option<String>,
    pub row: usize,
    pub column: usize,
    pub bbox: Option<BoundingBox>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableData {
    pub bbox: BoundingBox,
    pub rows: Vec<Vec<TableCell>>,
    pub irregular: bool,
    pub caption: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImageAsset {
    pub page_number: usize,
    pub bbox: BoundingBox,
    pub relative_path: String,
    pub mime_type: String,
    pub data: Vec<u8>,
    pub caption: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionReport {
    pub markdown: String,
    pub page_count: usize,
    pub warnings: Vec<ConversionWarning>,
    pub assets: Vec<AssetSummary>,
    /// Extracted image bytes for API clients that package downloadable assets.
    pub asset_files: Vec<ImageAsset>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSummary {
    pub page_number: usize,
    pub relative_path: String,
    pub mime_type: String,
    pub byte_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conversion {
    pub markdown: String,
    pub page_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionOptions {
    pub extract_images: bool,
    pub asset_output: Option<PathBuf>,
    pub asset_prefix: String,
    pub max_image_bytes: usize,
}

impl Default for ConversionOptions {
    fn default() -> Self {
        Self {
            extract_images: false,
            asset_output: None,
            asset_prefix: "images".into(),
            max_image_bytes: 16 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionError {
    message: String,
}
impl ConversionError {
    pub(crate) fn from_backend(error: impl fmt::Display) -> Self {
        Self {
            message: error.to_string(),
        }
    }
}
impl fmt::Display for ConversionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "PDF conversion failed: {}", self.message)
    }
}
impl std::error::Error for ConversionError {}
