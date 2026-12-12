use std::env::var_os;
use rocm_include::ver::{KNOWN_ROCM_VERSIONS, Version};

pub mod link;

macro_rules! build {
    ($($link:ident)? $(*$ver:ident)?) => {
        $crate::link::check_cfg();

        let roots = $crate::link::rocm_roots();

        $(
            let $ver = ();
            match ::rocm_include::ver::find_rocm_version(&roots) {
                Some(ver) => $crate::cfg_version("rocm_ver", ver, ::rocm_include::ver::KNOWN_ROCM_VERSIONS),
                None => if let Some(ver) = *::rocm_include::ver::ROCM_VERSION {
                    $crate::cfg_version("rocm_ver", ver, ::rocm_include::ver::KNOWN_ROCM_VERSIONS);
                },
            }
        )?

        if let Some(_component) = $crate::link::find_component(
            &roots,
            &["hip_runtime_api.h", "hip_runtime.h"],
            &["amdhip64"],
        ) {
            $(
                let $link = ();
                $crate::link::link_component(&_component);
            )?

            println!("cargo:rustc-cfg=hip");
        }
        build!(@component roots $([$link])? "hiprtc");

        build!(@component roots $([$link])? "hipblas");
        build!(@component roots $([$link])? "hipblaslt");
        build!(@component roots $([$link])? "hipdnn");
        build!(@component roots $([$link])? "hipfft");
        build!(@component roots $([$link])? "hipfile");
        build!(@component roots $([$link])? "hiprand");
        build!(@component roots $([$link])? "hipsolver");
        build!(@component roots $([$link])? "hipsparse");
        build!(@component roots $([$link])? "hipsparselt");
        build!(@component roots $([$link])? "hiptensor");

        build!(@component roots $([$link])? "rccl");

        build!(@component roots $([$link])? "rocalution");
        build!(@component roots $([$link])? "rocblas");
        build!(@component roots $([$link])? "rocfft");
        build!(@component roots $([$link])? "rocrand");
        build!(@component roots $([$link])? "rocsolver");
        build!(@component roots $([$link])? "rocsparse");
        build!(@component roots $([$link])? "roctx" "roctx64");

        build!(@component roots $([$link])? "miopen" "MIOpen");

        println!("cargo:rerun-if-env-changed=ROCM_PATH");
        println!("cargo:rerun-if-env-changed=ROCM_HOME");
    };

    (@component $roots:ident $([$link:ident])? $name:literal) => {
        build!(@component $roots $([$link])? $name $name);
    };

    (@component $roots:ident $([$link:ident])? $name:literal $lib:literal) => {
        if let Some(_component) = $crate::link::find_component(&$roots, &[concat!($name, ".h")], &[$lib]) {
            $(
                let $link = ();
                $crate::link::link_component(&_component);
            )?
            println!(concat!("cargo:rustc-cfg=", $name));
        }
    };
}

/// Finds available ROCm versions on system and adds cargo `#[cfg]`.
pub fn build_version_cfg() {
    build!(*_ver);
}

/// Adds cargo `#[cfg]`, links libraries, and finds available versions.
pub fn build_version_cfg_link() {
    build!(_link);

    if let Some(ver) = rocm_version_from_features() {
        if ver == (Version {
            major: 0,
            minor: 0,
        }) {
            println!("cargo:rustc-cfg=rocm_ver=dyn");
        }

        crate::cfg_version("rocm_ver", ver, ::rocm_include::ver::KNOWN_ROCM_VERSIONS);
    }
}

fn cfg_version(cfg: &str, ver: Version, known: &[&str]) {
    println!("cargo:rustc-cfg={cfg}={ver}");
    let formatted = format!("{}.{}", ver.major, ver.minor);
    if let Some(index) = known
        .iter()
        .position(|x| *x == formatted.as_str())
    {
        for ver in &known[index..] {
            println!("cargo:rustc-cfg={cfg}_since={ver}");
        }
    }
}

fn rocm_version_from_features() -> Option<Version> {
    assert_1_feature();

    if var_os("CARGO_FEATURE_ROCM_DYNAMIC").is_some() {
        return Some(Version {
            major: 0,
            minor: 0,
        });
    }

    if var_os("CARGO_FEATURE_ROCM_HOST").is_some() {
        let ver = *::rocm_include::ver::ROCM_VERSION;

        if ver.is_none() {
            println!("cargo::error=failed to detect ROCm host version");
        }

        return ver;
    }

    if var_os("CARGO_FEATURE_ROCM_LATEST").is_some() {
        return Some(Version::KNOWN_ROCM_VERSIONS[0]);
    }

    let mut ver = None;

    for (code, current_ver) in KNOWN_ROCM_VERSIONS.iter().zip(Version::KNOWN_ROCM_VERSIONS) {
        let code = code.replace('.', "_");

        if var_os(format!("CARGO_FEATURE_ROCM_{code}")).is_some() {
            ver = Some(*current_ver);
        }
    }

    ver
}

fn assert_1_feature() {
    let mut count = 0;

    count += var_os("CARGO_FEATURE_ROCM_DYNAMIC").is_some() as u8;
    count += var_os("CARGO_FEATURE_ROCM_HOST").is_some() as u8;
    count += var_os("CARGO_FEATURE_ROCM_LATEST").is_some() as u8;

    for code in KNOWN_ROCM_VERSIONS {
        let code = code.replace('.', "_");

        count += var_os(format!("CARGO_FEATURE_ROCM_{code}")).is_some() as u8;
    }

    if count == 0 {
        println!("cargo::error=expected exactly one ROCm version feature, found none");
    } else if count != 1 {
        println!("cargo::error=expected exactly one ROCm version feature, found multiple");
    }
}

rocm_include::doctest!(readme: "../README.md");
