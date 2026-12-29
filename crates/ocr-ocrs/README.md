# cowch-ocr-ocrs

`OcrEngine` backed by [ocrs](https://github.com/robertknight/ocrs), plus the scoreboard layout (`layout::locate`) and `board::read_teams`.

## Models

Downloaded at dev time into the git-ignored `models/` folder at the repo root. ocrs 0.14 uses `.onnx`; the old `.rten` URLs return 403.

```sh
mkdir -p models
for m in text-detection text-recognition; do
  curl -fLo models/$m.onnx https://ocrs-models.s3-accelerate.amazonaws.com/$m.onnx
done
```

## Sample run

Needs `samples/ref/` (git-ignored). Build in release; debug ocrs is very slow.

```sh
cargo run --release -p cowch-ocr-ocrs --example read_samples -- \
  samples/ref models --truth crates/ocr-ocrs/examples/stats_truth.txt
```

`--panel` prints the hero panel pairs per board instead.

`stats_truth.txt` holds hand-checked stats for boards 04, 20 and 33, ours first. `--names <file>` scores names the same way (`<n> NAME` per row); keep that file out of git.
