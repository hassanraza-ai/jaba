# Upstream Zed dependency licenses

These are third-party notices for the locked dependencies of the private Zed adapter. They do not specify a license for Jaba. The builder matches the revision in each crate's .cargo_vcs_info.json and refuses a previously unreviewed revision that lacks its own license texts.

| Source revision | Files at repository root |
| --- | --- |
| [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable/tree/ceb4475d237b0296a3ddb946e0337fb658743ccc) | LICENSE-APACHE and LICENSE-MIT |
| [wasm-tools](https://github.com/bytecodealliance/wasm-tools/tree/3b3e1ac6c309c807a956ffffb8276a621a0a50fa) | LICENSE-APACHE, LICENSE-MIT and LICENSE-Apache-2.0_WITH_LLVM-exception |
| [wit-bindgen](https://github.com/bytecodealliance/wit-bindgen/tree/d8994a329a74f6eb96c080b42765e42af6ef5be6) | Same three blobs as wasm-tools |

The Apache text is identical in all three repositories. Two distinct MIT files retain their respective copyrights. The builder restores the last blank line of the LLVM exception text to match the upstream file exactly.
