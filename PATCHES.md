# Local regression, correlation and file handling

- [Keep the mean of tied observations finite across weight scales](https://github.com/cheezeeerd/rcompat-locfit/compare/cfeb67d53910d822c789f59c50a49c90430e9165...92b69a16c8fe45b9f10ad351fb2b55e98c19a048) · [patch](https://github.com/cheezeeerd/rcompat-locfit/compare/cfeb67d53910d822c789f59c50a49c90430e9165...92b69a16c8fe45b9f10ad351fb2b55e98c19a048.patch)

Five observations at the same x gave 0 instead of 0.3 after rescaling their weights. I kept the original summation order for ordinary inputs. All 5,000 ordinary cases I compared matched bit for bit.

## Other changes

Open a project to see individual diffs. Each patch link gives you the commits for that change. Some are alternatives or build on earlier work, as marked.

<details>
<summary>rcompat-locfit</summary>

- [Reuse bandwidths and coordinate order for repeated predictions](https://github.com/cheezeeerd/rcompat-locfit/compare/cfeb67d53910d822c789f59c50a49c90430e9165...36df79d1a0332533d33f2f1959fba3cce491c57c) · [patch](https://github.com/cheezeeerd/rcompat-locfit/compare/cfeb67d53910d822c789f59c50a49c90430e9165...36df79d1a0332533d33f2f1959fba3cce491c57c.patch)<br>
  Five commits on main. The speedup depends on batch size and input order. Overlaps the pending quadratic fit change.

</details>

<details>
<summary>rcompat-lbfgsb</summary>

- [Check finite differences and supplied gradients in user units](https://github.com/cheezeeerd/rcompat-lbfgsb/compare/2c6a9f81e52772e8e233fe60c1eed591e6291f33...68dd654800acbdef99e5dd5f10f9ff8b9e6d934e) · [patch](https://github.com/cheezeeerd/rcompat-lbfgsb/compare/2c6a9f81e52772e8e233fe60c1eed591e6291f33...68dd654800acbdef99e5dd5f10f9ff8b9e6d934e.patch)<br>
  Based on the bounds change in rcompat-lbfgsb 2.

</details>

<details>
<summary>min-rust-corr</summary>

- [Reuse row orders for bicor with missing values](https://github.com/cheezeeerd/min-rust-corr-1/compare/921ee5a43bfc92dca332a1b71d64921f0e118670...10be264c5b9248429679f4eb50c24d7e94ffbf27) · [patch](https://github.com/cheezeeerd/min-rust-corr-1/compare/921ee5a43bfc92dca332a1b71d64921f0e118670...10be264c5b9248429679f4eb50c24d7e94ffbf27.patch)<br>
  Alternative for larger overlaps. Keeps direct selection for smaller samples.
- [Preserve fractional bicor medians across offsets and extreme scales](https://github.com/cheezeeerd/min-rust-corr-1/compare/fc26107ec6f5e6847b8d8ce964f353d4d99f3fb1...076d195f1a0471f9719a466a91dc54f90bccae51) · [patch](https://github.com/cheezeeerd/min-rust-corr-1/compare/fc26107ec6f5e6847b8d8ce964f353d4d99f3fb1...076d195f1a0471f9719a466a91dc54f90bccae51.patch)<br>
  Based on MinCorr 7.
- [Borrow complete input vectors for single-pair correlations](https://github.com/cheezeeerd/min-rust-corr-1/compare/921ee5a43bfc92dca332a1b71d64921f0e118670...5395cfefec60436fa4f51bcf815cabfcda79d737) · [patch](https://github.com/cheezeeerd/min-rust-corr-1/compare/921ee5a43bfc92dca332a1b71d64921f0e118670...5395cfefec60436fa4f51bcf815cabfcda79d737.patch)
- [Stage legacy archive members in a per-run directory](https://github.com/cheezeeerd/min-rust-corr-1/compare/3d5d8fc418194bbf7e6b35e5073472a2589059a7...6c80d2559e069d361d45461d82dde478c6e7c3de) · [patch](https://github.com/cheezeeerd/min-rust-corr-1/compare/3d5d8fc418194bbf7e6b35e5073472a2589059a7...6c80d2559e069d361d45461d82dde478c6e7c3de.patch)<br>
  Based on MinCorr 5. Checked 128 temporary-file layouts plus 24 failure cases.
- [Retry gapped MultiIndex matches using the stored level codes](https://github.com/cheezeeerd/min-rust-corr-1/compare/26acac2626f17d26bc09abeaeeaf23db0c920f7b...1de57358e0d32d5e018ee1ad8eccb6a3cf023044) · [patch](https://github.com/cheezeeerd/min-rust-corr-1/compare/26acac2626f17d26bc09abeaeeaf23db0c920f7b...1de57358e0d32d5e018ee1ad8eccb6a3cf023044.patch)<br>
  Based on MinCorr 4. Handles an older pandas behavior.
- [Align packed NumPy fields before passing them to Rust](https://github.com/cheezeeerd/min-rust-corr-1/compare/921ee5a43bfc92dca332a1b71d64921f0e118670...51f980e121ca4a32dce33291b802ba118dfbcc7c) · [patch](https://github.com/cheezeeerd/min-rust-corr-1/compare/921ee5a43bfc92dca332a1b71d64921f0e118670...51f980e121ca4a32dce33291b802ba118dfbcc7c.patch)

</details>

<details>
<summary>rsdeseq2</summary>

- [Handle short reads and locate malformed multiline records](https://github.com/cheezeeerd/rsdeseq2/compare/6b1323b5ad8ab83b547265deb31feb7ef226e8cf...88cacdd09d63e29144b355ae1169e56c5f3fba09) · [patch](https://github.com/cheezeeerd/rsdeseq2/compare/6b1323b5ad8ab83b547265deb31feb7ef226e8cf...88cacdd09d63e29144b355ae1169e56c5f3fba09.patch)<br>
  The diagnostic change adds work on quoted input.

</details>

<details>
<summary>riina</summary>

- [Recover playable history entries around a malformed record](https://github.com/cheezeeerd/riina/compare/758bfd171d2989b8e475558b41f0d361184355c3...64a3f4224001cf282adf90a7d4d6ad2642dc5d84) · [patch](https://github.com/cheezeeerd/riina/compare/758bfd171d2989b8e475558b41f0d361184355c3...64a3f4224001cf282adf90a7d4d6ad2642dc5d84.patch)
- [Keep late saves from restoring cleared playback history](https://github.com/cheezeeerd/riina/compare/758bfd171d2989b8e475558b41f0d361184355c3...72921f050c8b294d6ba9df3b2b9e958c70635a8f) · [patch](https://github.com/cheezeeerd/riina/compare/758bfd171d2989b8e475558b41f0d361184355c3...72921f050c8b294d6ba9df3b2b9e958c70635a8f.patch)
- [Cancel superseded playlist folder scans](https://github.com/cheezeeerd/riina/compare/758bfd171d2989b8e475558b41f0d361184355c3...eaa70ee54a9e9b3bb32d72316df12f19ecf929b4) · [patch](https://github.com/cheezeeerd/riina/compare/758bfd171d2989b8e475558b41f0d361184355c3...eaa70ee54a9e9b3bb32d72316df12f19ecf929b4.patch)
- [Reuse series names and limit the search for matching subtitles](https://github.com/cheezeeerd/riina/compare/758bfd171d2989b8e475558b41f0d361184355c3...f4139ca99c19179702ba50f864bf8fd452e8bde7) · [patch](https://github.com/cheezeeerd/riina/compare/758bfd171d2989b8e475558b41f0d361184355c3...f4139ca99c19179702ba50f864bf8fd452e8bde7.patch)

</details>

<details>
<summary>magic-scroll-windows</summary>

- [Let the setup menu retry an interrupted download](https://github.com/cheezeeerd/magic-scroll-windows/compare/f0ddfd8e62f3621a6929ea9c514dc4e8d7a37764...ca565642a58468cbaf1e03e96b1a0e590570123a) · [patch](https://github.com/cheezeeerd/magic-scroll-windows/compare/f0ddfd8e62f3621a6929ea9c514dc4e8d7a37764...ca565642a58468cbaf1e03e96b1a0e590570123a.patch)<br>
  Simulated interrupted downloads. No physical Windows device test.

</details>
