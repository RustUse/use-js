use use_nuxt::{NuxtConfigFile, NuxtDirectoryKind, NuxtRenderingMode, NuxtVersionFamily};

fn main() {
    assert_eq!(NuxtVersionFamily::Nuxt3.as_str(), "nuxt3");
    assert_eq!(NuxtDirectoryKind::Composables.as_str(), "composables");
    assert_eq!(NuxtRenderingMode::Ssr.as_str(), "ssr");
    assert_eq!(NuxtConfigFile::TypeScript.as_str(), "nuxt.config.ts");
}
