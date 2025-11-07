use anyhow::{Context, Result, anyhow};
use ffmpeg_next as ffmpeg;
use libkeyfinder_sys::AudioData;

/// Decode an audio file into PCM samples for key detection.
///
/// This function handles the ffmpeg dance to decode any type of audio stream
/// into 16-bit PCM samples, which are then converted to f32 for libkeyfinder.
pub fn decode_audio_file(path: &str) -> Result<AudioData> {
    ffmpeg::init().context("Failed to initialize ffmpeg")?;

    // Suppress ffmpeg warnings and errors
    ffmpeg::log::set_level(ffmpeg::log::Level::Quiet);

    // Open the file for decoding
    let mut format_context = ffmpeg::format::input(&path)
        .context("Unable to open audio file (File doesn't exist or unhandled format)")?;

    // Get the audio stream from the context
    let audio_stream = format_context
        .streams()
        .best(ffmpeg::media::Type::Audio)
        .ok_or_else(|| anyhow!("File does not have any audio streams"))?;

    let stream_index = audio_stream.index();

    // Get the codec context and decoder
    let codec_context = ffmpeg::codec::context::Context::from_parameters(audio_stream.parameters())
        .context("Failed to get codec context")?;

    let mut decoder = codec_context
        .decoder()
        .audio()
        .context("Unsupported audio stream")?;

    // Setup the audio resample context. We only need this if the audio
    // isn't already in 16-bit PCM format
    let target_format = ffmpeg::format::Sample::I16(ffmpeg::format::sample::Type::Packed);
    let needs_resample = decoder.format() != target_format;

    let mut resampler = if needs_resample {
        Some(
            ffmpeg::software::resampling::context::Context::get(
                decoder.format(),
                decoder.channel_layout(),
                decoder.rate(),
                target_format,
                decoder.channel_layout(),
                decoder.rate(),
            )
            .context("Unable to create audio resampler")?,
        )
    } else {
        None
    };

    // Populate the KeyFinder::AudioData object with decoded samples
    let mut audio = AudioData::new();
    audio.set_frame_rate(decoder.rate());
    audio.set_channels(decoder.channels() as u32);

    let mut decoded_frame = ffmpeg::frame::Audio::empty();

    // Process all packets in the audio stream
    for (stream, packet) in format_context.packets() {
        if stream.index() == stream_index {
            decoder.send_packet(&packet)?;

            while decoder.receive_frame(&mut decoded_frame).is_ok() {
                process_frame(&decoded_frame, &mut resampler, &mut audio)?;
            }
        }
    }

    // Flush the decoder
    decoder.send_eof()?;
    while decoder.receive_frame(&mut decoded_frame).is_ok() {
        process_frame(&decoded_frame, &mut resampler, &mut audio)?;
    }

    Ok(audio)
}

/// Process a decoded audio frame, optionally resampling it to S16 format.
fn process_frame(
    frame: &ffmpeg::frame::Audio,
    resampler: &mut Option<ffmpeg::software::resampling::context::Context>,
    audio: &mut AudioData,
) -> Result<()> {
    if let Some(resampler) = resampler {
        let mut resampled_frame = ffmpeg::frame::Audio::empty();
        resampler.run(frame, &mut resampled_frame)?;
        convert_frame_to_samples(&resampled_frame, audio)
    } else {
        convert_frame_to_samples(frame, audio)
    }
}

/// Convert S16 audio frame samples to f32 and populate the AudioData object.
///
/// Since we're dealing with 16-bit samples, we convert the data pointer to i16
/// and normalize the values to the range [-1.0, 1.0] for libkeyfinder.
fn convert_frame_to_samples(frame: &ffmpeg::frame::Audio, audio: &mut AudioData) -> Result<()> {
    let channels = frame.channels() as usize;
    let samples_per_channel = frame.samples();
    let total_samples = samples_per_channel * channels;

    // Get the raw data as i16 samples (S16 format)
    let data = frame.data(0);
    let sample_data =
        unsafe { std::slice::from_raw_parts(data.as_ptr() as *const i16, total_samples) };

    // Convert i16 to f32 in the range [-1.0, 1.0] and extend the audio data
    audio.extend(sample_data.iter().map(|&sample| sample as f32 / 32768.0));

    Ok(())
}
