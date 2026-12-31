# Audio sources

WTFU 0.1.1 embeds the original 0.1.0 mix and four independent layers. All are mono signed 16-bit little-endian PCM at 22,050 Hz. The default mix uses the original bytes. Custom settings use separate stems so muting one layer does not remove another.

Run `python3 scripts/mix.py --stems-only` with eSpeak NG installed to regenerate the independent layers. Omit the flag to also rebuild the default tracks. Synthetic speech samples may vary slightly between runs. Bells, barks and the buzzer are synthesized by the script. No external recordings or voice weights are included.

Local tracks are decoded by the unmodified [Symphonia 0.5.5](https://crates.io/crates/symphonia/0.5.5) libraries, under [MPL 2.0](https://www.mozilla.org/MPL/2.0/). Their source is available from [crates.io](https://crates.io/search?q=symphonia). Run `cargo vendor --locked` in a source checkout to obtain all exact dependency sources and license notices listed in Cargo.lock. Local files supplied at runtime remain the user's own and are never uploaded.
