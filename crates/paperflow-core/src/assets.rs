use crate::model::{ConversionError, ImageAsset};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(crate) fn safe_prefix(prefix: &str) -> String {
    prefix
        .split('/')
        .filter(|part| !part.is_empty() && *part != "." && *part != "..")
        .map(|part| {
            part.chars()
                .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
                .collect::<String>()
        })
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("/")
}

pub(crate) fn write_asset(asset: &ImageAsset, output: &Path) -> Result<PathBuf, ConversionError> {
    let relative = PathBuf::from(&asset.relative_path);
    if relative.is_absolute()
        || relative
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(ConversionError::from_backend(
            "asset path escaped output directory",
        ));
    }
    let path = output.join(&relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(ConversionError::from_backend)?;
    }
    fs::write(&path, &asset.data).map_err(ConversionError::from_backend)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sanitizes_asset_prefix() {
        assert_eq!(safe_prefix("../images//page"), "images/page");
    }
}
