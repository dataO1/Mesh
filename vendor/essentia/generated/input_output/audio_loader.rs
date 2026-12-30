/// This algorithm loads the single audio stream contained in a given audio or video
/// file. Supported formats are all those supported by the FFmpeg library including
/// wav, aiff, flac, ogg and mp3.
///
/// This algorithm will throw an exception if it was not properly configured which
/// is normally due to not specifying a valid filename. Invalid names comprise those
/// with extensions different than the supported  formats and non existent files. If
/// using this algorithm on Windows, you must ensure that the filename is encoded as
/// UTF-8
///
/// Note: ogg files are decoded in reverse phase, due to be using ffmpeg library.
///
/// References:
///   [1] WAV - Wikipedia, the free encyclopedia,
///  http://en.wikipedia.org/wiki/Wav
///   [2] Audio Interchange File Format - Wikipedia, the free encyclopedia,
///  http://en.wikipedia.org/wiki/Aiff
///   [3] Free Lossless Audio Codec - Wikipedia, the free encyclopedia,
///  http://en.wikipedia.org/wiki/Flac
///   [4] Vorbis - Wikipedia, the free encyclopedia,
///  http://en.wikipedia.org/wiki/Vorbis
///   [5] MP3 - Wikipedia, the free encyclopedia,
///  http://en.wikipedia.org/wiki/Mp3
#[allow(dead_code)]
pub struct AudioLoader<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> AudioLoader<'a, crate::Initialized> {
    /// Sets the `filename` parameter.
    ///
    /// the name of the file from which to read
    pub fn filename(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("filename", value)?;
        Ok(self)
    }
    /// Sets the `audioStream` parameter.
    ///
    /// audio stream index to be loaded. Other streams are no taken into account (e.g.
    /// if stream 0 is video and 1 is audio use index 0 to access it.)
    pub fn audio_stream(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("audioStream", value)?;
        Ok(self)
    }
    /// Sets the `computeMD5` parameter.
    ///
    /// compute the MD5 checksum
    pub fn compute_md_5(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("computeMD5", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        AudioLoader<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(AudioLoader {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> AudioLoader<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    pub fn compute(
        &mut self,
    ) -> Result<AudioLoaderResult<'a, '_>, crate::algorithm::ComputeError> {
        Ok(AudioLoaderResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for AudioLoader<'a, crate::Initialized> {
    type Output = AudioLoader<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("AudioLoader")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct AudioLoaderResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> AudioLoaderResult<'algorithm, 'result> {
    /// Get the `audio` output from the computation result.
    ///
    /// # Description
    ///
    /// the input audio signal
    pub fn audio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorStereoSample>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("audio")?)
    }
    /// Get the `sampleRate` output from the computation result.
    ///
    /// # Description
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("sampleRate")?)
    }
    /// Get the `md5` output from the computation result.
    ///
    /// # Description
    ///
    /// the MD5 checksum of raw undecoded audio payload
    pub fn md_5(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("md5")?)
    }
    /// Get the `codec` output from the computation result.
    ///
    /// # Description
    ///
    /// the codec that is used to decode the input audio
    pub fn codec(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("codec")?)
    }
    /// Get the `numberChannels` output from the computation result.
    ///
    /// # Description
    ///
    /// the number of channels
    pub fn number_channels(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("numberChannels")?)
    }
    /// Get the `bit_rate` output from the computation result.
    ///
    /// # Description
    ///
    /// the bit rate of the input audio, as reported by the decoder codec
    pub fn bit_rate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bit_rate")?)
    }
}
