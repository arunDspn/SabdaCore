use rustfft::{FftPlanner, num_complex::Complex};


/// Result of the audio analysis.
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

/// Analyzes the given audio samples and returns metrics.
///
/// # Arguments
///
/// * `samples` - A slice of floating point audio samples (typically -1.0 to 1.0).
/// * `sample_rate` - The sample rate of the audio (e.g., 44100).
///
/// # Returns
///
/// * `AudioAnalysis` struct containing the calculated metrics.
pub fn analyze_audio(samples: &[f32], sample_rate: u32) -> AudioAnalysis {
    let spectrum = calculate_spectrum(samples);
    let warmth = calculate_warmth(&spectrum, sample_rate);
    let clarity = calculate_clarity(&spectrum, sample_rate);
    let clipping = calculate_clipping(samples);

    AudioAnalysis {
        spectrum,
        warmth,
        clarity,
        clipping,
    }
}

fn calculate_spectrum(samples: &[f32]) -> Vec<f32> {
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(samples.len());

    let mut buffer: Vec<Complex<f32>> = samples.iter()
        .map(|&x| Complex { re: x, im: 0.0 })
        .collect();

    fft.process(&mut buffer);

    // Return magnitude of the first half (Nyquist frequency)
    buffer.iter()
        .take(buffer.len() / 2)
        .map(|c| c.norm())
        .collect()
}

fn calculate_warmth(spectrum: &[f32], sample_rate: u32) -> f32 {
    if spectrum.is_empty() {
        return 0.0;
    }
    
    // Warmth: 100Hz - 500Hz
    let low_freq = 100.0;
    let high_freq = 500.0;
    
    calculate_band_energy_ratio(spectrum, sample_rate, low_freq, high_freq)
}

fn calculate_clarity(spectrum: &[f32], sample_rate: u32) -> f32 {
    if spectrum.is_empty() {
        return 0.0;
    }

    // Clarity: > 2000Hz
    let low_freq = 2000.0;
    let high_freq = sample_rate as f32 / 2.0; // Nyquist
    
    calculate_band_energy_ratio(spectrum, sample_rate, low_freq, high_freq)
}

fn calculate_band_energy_ratio(spectrum: &[f32], sample_rate: u32, min_freq: f32, max_freq: f32) -> f32 {
    let total_energy: f32 = spectrum.iter().sum();
    if total_energy == 0.0 {
        return 0.0;
    }

    let bin_size = sample_rate as f32 / (spectrum.len() * 2) as f32;
    
    let min_bin = (min_freq / bin_size).floor() as usize;
    let max_bin = (max_freq / bin_size).ceil() as usize;
    
    let min_bin = min_bin.min(spectrum.len());
    let max_bin = max_bin.min(spectrum.len());
    
    let band_energy: f32 = spectrum[min_bin..max_bin].iter().sum();
    
    band_energy / total_energy
}

fn calculate_clipping(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let clipped_count = samples.iter().filter(|&&x| x.abs() >= 0.99).count();
    clipped_count as f32 / samples.len() as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    fn generate_sine_wave(freq: f32, sample_rate: u32, duration_secs: f32) -> Vec<f32> {
        let sample_count = (sample_rate as f32 * duration_secs) as usize;
        (0..sample_count)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                (2.0 * PI * freq * t).sin()
            })
            .collect()
    }

    #[test]
    fn test_spectrum_peak() {
        let sample_rate = 44100;
        let freq = 440.0; // A4
        let samples = generate_sine_wave(freq, sample_rate, 0.1); // 0.1s
        
        let spectrum = calculate_spectrum(&samples);
        
        // Find peak bin
        let (peak_bin, _) = spectrum.iter().enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .unwrap();
            
        let bin_size = sample_rate as f32 / (samples.len() as f32); // Note: calculate_spectrum returns len/2, but FFT size was len
        let peak_freq = peak_bin as f32 * bin_size;
        
        // Check if peak is close to 440Hz
        assert!((peak_freq - freq).abs() < bin_size);
    }

    #[test]
    fn test_warmth() {
        let sample_rate = 44100;
        
        // Warm signal (300Hz)
        let warm_samples = generate_sine_wave(300.0, sample_rate, 0.1);
        let warm_spectrum = calculate_spectrum(&warm_samples);
        let warmth_score = calculate_warmth(&warm_spectrum, sample_rate);
        
        // Cold signal (3000Hz)
        let cold_samples = generate_sine_wave(3000.0, sample_rate, 0.1);
        let cold_spectrum = calculate_spectrum(&cold_samples);
        let cold_score = calculate_warmth(&cold_spectrum, sample_rate);
        
        assert!(warmth_score > cold_score, "Warm signal should have higher warmth score");
        assert!(warmth_score > 0.8, "Warm signal should be very warm");
        assert!(cold_score < 0.1, "Cold signal should have low warmth");
    }

    #[test]
    fn test_clarity() {
        let sample_rate = 44100;
        
        // Clear signal (3000Hz)
        let clear_samples = generate_sine_wave(3000.0, sample_rate, 0.1);
        let clear_spectrum = calculate_spectrum(&clear_samples);
        let clarity_score = calculate_clarity(&clear_spectrum, sample_rate);
        
        // Muddy signal (300Hz)
        let muddy_samples = generate_sine_wave(300.0, sample_rate, 0.1);
        let muddy_spectrum = calculate_spectrum(&muddy_samples);
        let muddy_score = calculate_clarity(&muddy_spectrum, sample_rate);
        
        assert!(clarity_score > muddy_score, "Clear signal should have higher clarity score");
        assert!(clarity_score > 0.8, "Clear signal should be very clear");
        assert!(muddy_score < 0.1, "Muddy signal should have low clarity");
    }

    #[test]
    fn test_clipping() {
        let samples = vec![0.5, 0.8, 1.0, -1.2, 0.1, -0.99];
        let clipping = calculate_clipping(&samples);
        
        // 3 samples are >= 0.99 or <= -0.99 (1.0, -1.2, -0.99)
        // Total 6 samples. 3/6 = 0.5
        assert_eq!(clipping, 0.5);
    }
}
