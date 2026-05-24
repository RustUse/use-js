use use_next::{NextJsConfigFile, NextJsRouteSegment, NextJsRuntimeKind};

fn main() -> Result<(), use_next::NextJsRouteError> {
    let segment = NextJsRouteSegment::new("blog")?;

    assert_eq!(segment.as_str(), "blog");
    assert_eq!(NextJsRuntimeKind::Edge.as_str(), "edge");
    assert_eq!(NextJsConfigFile::NextConfigTs.as_str(), "next.config.ts");
    Ok(())
}
