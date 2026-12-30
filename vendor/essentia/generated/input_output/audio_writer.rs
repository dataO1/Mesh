/// This algorithm encodes an input stereo signal into a stereo audio file.
///
/// The algorithm uses the FFmpeg library. Supported formats are wav, aiff, mp3,
/// flac and ogg. The default FFmpeg encoders are used for each format.
///
/// An exception is thrown when other extensions are given. Note that to encode in
/// mp3 format it is mandatory that FFmpeg was configured with mp3 enabled.
#[allow(dead_code)]
pub struct AudioWriter<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> AudioWriter<'a, crate::Initialized> {
    /// Sets the `filename` parameter.
    ///
    /// the name of the encoded file
    pub fn filename(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("filename", value)?;
        Ok(self)
    }
    /// Sets the `format` parameter.
    ///
    /// the audio output format
    pub fn format(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("format", value)?;
        Ok(self)
    }
    /// Sets the `bitrate` parameter.
    ///
    /// the audio bit rate for compressed formats [kbps]
    pub fn bitrate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("bitrate", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the audio sampling rate [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        AudioWriter<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(AudioWriter {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> AudioWriter<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `audio`: the audio signal
    pub fn compute(
        &mut self,
        audio: impl crate::data::TryIntoDataContainer<crate::phantom::VectorStereoSample>,
    ) -> Result<AudioWriterResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("audio", audio)?;
        Ok(AudioWriterResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for AudioWriter<'a, crate::Initialized> {
    type Output = AudioWriter<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("AudioWriter")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct AudioWriterResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> AudioWriterResult<'algorithm, 'result> {}
