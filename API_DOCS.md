# ŚabdaCore API Documentation

## Overview

ŚabdaCore is a cross-platform, stateless, and lightweight audio analysis library written in Rust. It provides essential audio metrics such as spectrum analysis, warmth, clarity, and clipping detection.

## Installation

Add the following to your `Cargo.toml`:

```toml
[dependencies]
sabda_core = { path = "." } # Or git repository URL
```

## API Reference

### `AudioAnalysis` Struct

The `AudioAnalysis` struct holds the results of the audio analysis.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct AudioAnalysis {
    /// Frequency breakdown of the audio (magnitude of frequency bins).
    pub spectrum: Vec<f32>,
    /// Measure of richness and low-mid fullness (0.0 to 1.0).
    pub warmth: f32,
    /// Measure of high-frequency detail (0.0 to 1.0).
    pub clarity: f32,
    /// Percentage of samples that are clipping (0.0 to 1.0).
    pub clipping: f32,
}
```

- **`spectrum`**: A vector of floating-point numbers representing the magnitude of frequency bins. The size of this vector depends on the input sample size (typically `samples.len() / 2`).
- **`warmth`**: A float between 0.0 and 1.0 indicating the "warmth" of the audio, derived from low-mid frequency energy (100Hz - 500Hz).
- **`clarity`**: A float between 0.0 and 1.0 indicating the "clarity" of the audio, derived from high-frequency energy (> 2000Hz).
- **`clipping`**: A float between 0.0 and 1.0 representing the fraction of samples that exceed the clipping threshold (absolute value >= 0.99).

### `analyze_audio` Function

The main entry point for the library. It processes a slice of audio samples and returns an `AudioAnalysis` struct.

```rust
pub fn analyze_audio(samples: &[f32], sample_rate: u32) -> AudioAnalysis
```

#### Arguments

- **`samples`**: A slice of `f32` audio samples. These should typically be normalized between -1.0 and 1.0.
- **`sample_rate`**: The sample rate of the audio data in Hz (e.g., 44100).

#### Returns

- Returns an `AudioAnalysis` struct containing the calculated metrics.

## Example Usage

```rust
use sabda_core::analyze_audio;

fn main() {
    // Example: Generate 1 second of silence
    let sample_rate = 44100;
    let samples = vec![0.0; sample_rate as usize];

    // Analyze the audio
    let analysis = analyze_audio(&samples, sample_rate);

    println!("Warmth: {}", analysis.warmth);
    println!("Clarity: {}", analysis.clarity);
    println!("Clipping: {}", analysis.clipping);
    println!("Spectrum bins: {}", analysis.spectrum.len());
}
```
