fn main() {
    {
        let known_vers = rocm_include::ver::KNOWN_ROCM_VERSIONS
            .iter()
            .map(|ft| format!("rocm-{ft}"))
            .collect::<Box<[_]>>();
        let known_vers = known_vers
            .iter()
            .map(|str| str.as_str())
            .collect::<Box<[_]>>();

        briny_env::ft::mece_features(
            [
                "rocm-dynamic",
                "rocm-host",
                "rocm-latest",
            ]
            .into_iter()
            .chain(known_vers),
            "expected exactly one ROCm version feature",
        );

        briny_env::ft::require_all(
            "rocm-dynamic",
            ["dynamic-loading"],
            "cannot dynamically detect ROCm version at build time, try enabling dynamic loading",
        );
    }

    rocm_build::build_version_cfg_link();
}
