use rustpotter::{Rustpotter, RustpotterConfig, SampleFormat};
use std::sync::{Arc, Mutex};

pub struct HotwordDetector {
    rustpotter: Arc<Mutex<Rustpotter>>,
}

impl HotwordDetector {
    pub fn new(wakeword_path: &str) -> Result<Self, String> {
        let mut config = RustpotterConfig::default();
        
        // Configure for Discord audio format
        // Songbird provides 48kHz stereo i16 samples
        config.fmt.sample_format = SampleFormat::I16;
        config.fmt.sample_rate = 48000;
        config.fmt.channels = 2;
        
        // Detection configuration
        config.detector.threshold = 0.5;  // Adjust based on testing
        config.detector.avg_threshold = 0.2;
        config.detector.min_scores = 5;  // Require 5 partial detections
        
        let mut rustpotter = Rustpotter::new(&config)
            .map_err(|e| format!("Failed to create rustpotter: {:?}", e))?;
        
        // Load the wakeword with a name
        rustpotter.add_wakeword_from_file("ok_garmin_video_speichern", wakeword_path)
            .map_err(|e| format!("Failed to load wakeword from {}: {:?}", wakeword_path, e))?;
        
        Ok(HotwordDetector {
            rustpotter: Arc::new(Mutex::new(rustpotter)),
        })
    }
    
    /// Process audio samples and check for hotword detection
    /// Returns true if hotword was detected
    pub fn process(&self, audio: &[i16]) -> bool {
        let mut detector = self.rustpotter.lock().unwrap();
        
        // Convert i16 samples to bytes for processing
        let audio_bytes: Vec<u8> = audio
            .iter()
            .flat_map(|&sample| sample.to_le_bytes())
            .collect();
        
        // Process the audio in chunks that match rustpotter's frame size
        let bytes_per_frame = detector.get_bytes_per_frame();
        
        for chunk in audio_bytes.chunks(bytes_per_frame) {
            if chunk.len() == bytes_per_frame {
                if let Some(detection) = detector.process_bytes(chunk) {
                    println!("Hotword detected! Name: {}, Score: {}, Counter: {}", 
                             detection.name, detection.score, detection.counter);
                    return true;
                }
            }
        }
        
        false
    }
}
