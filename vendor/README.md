# Rsht dependency patches

The published Rust crate archives are the base for these local changes. The generated Cargo.toml in each directory drives the build. Cargo.toml.orig is the unchanged upstream reference. The release source archive includes this directory and the regression tests.

| Base crate | Change and removal condition |
| --- | --- |
| [glib 0.18.5](https://crates.io/crates/glib/0.18.5) | Applied [gtk-rs #1343](https://github.com/gtk-rs/gtk-rs-core/pull/1343) to variant_iter.rs. The variadic output argument is now mutable. Remove when the GTK dependencies support GLib 0.20 or later. |
| [glib-macros 0.18.5](https://crates.io/crates/glib-macros/0.18.5) and [gtk3-macros 0.18.2](https://crates.io/crates/gtk3-macros/0.18.2) | Use proc-macro-error3 in manifests and imports. Both earlier generations are unmaintained. Revisit with the GTK upgrade. |
| [lofty 0.25.5](https://crates.io/crates/lofty/0.25.5) | Use pastey under the existing paste import. Added the matching upstream license files from packaging/licenses. Remove once Lofty switches macros. |
| [keyring 3.6.3](https://crates.io/crates/keyring/3.6.3) | The crypto-rust feature targets only the synchronous dbus-secret-service path. The unused async backend pulled zbus 4 into the lockfile. Compilation rejects enabling that backend in this patch. Keep encrypted transport enabled. Revisit when upgrading the credential store. |
| [worker 0.8.7](https://crates.io/crates/worker/0.8.7) | Made Chrono optional in Cargo.toml, date.rs and durable.rs. Timezone support opts back in. The servers use the JavaScript date API. Remove when upstream makes these conversions optional. |

Run cargo audit, then python3 packaging/audit-vendor.py to check upstream versions of local crates. The latter deliberately reports [RUSTSEC-2024-0429](https://rustsec.org/advisories/RUSTSEC-2024-0429.html) against the original version and checks that the source fix remains. Run cargo test --locked --test glib_variant on Linux for the runtime regression test.

## Remaining maintenance warnings

Linux screen readers use AccessKit and AT-SPI. Their current releases still require the standalone [zvariant](https://rustsec.org/advisories/RUSTSEC-2026-0370.html), [zbus_names](https://rustsec.org/advisories/RUSTSEC-2026-0371.html) and [zvariant_derive](https://rustsec.org/advisories/RUSTSEC-2026-0372.html) crates. Keep accessibility enabled. Follow the AccessKit migration to zbus 6, then test with a screen reader before removing the warnings from the release checklist.
