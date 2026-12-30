/// This algorithm loads the raw audio data from an audio file, downmixes it to
/// mono and normalizes using replayGain. The audio is resampled in case the given
/// sampling rate does not match the sampling rate of the input signal and is
/// normalized by the given replayGain value.
///
/// This algorithm uses MonoLoader and therefore inherits all of its input
/// requirements and exceptions.
///
/// References:
///   [1] Replay Gain - A Proposed Standard,
///   http://replaygain.hydrogenaudio.org
#[allow(dead_code)]
pub struct EasyLoader<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> EasyLoader<'a, crate::Initialized> {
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
    /// Sets the `downmix` parameter.
    ///
    /// the mixing type for stereo files
    pub fn downmix(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("downmix", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the output sampling rate [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `startTime` parameter.
    ///
    /// the start time of the slice to be extracted [s]
    pub fn start_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("startTime", value)?;
        Ok(self)
    }
    /// Sets the `replayGain` parameter.
    ///
    /// the value of the replayGain that should be used to normalize the signal [dB]
    pub fn replay_gain(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("replayGain", value)?;
        Ok(self)
    }
    /// Sets the `endTime` parameter.
    ///
    /// the end time of the slice to be extracted [s]
    pub fn end_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("endTime", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        EasyLoader<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(EasyLoader {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> EasyLoader<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    pub fn compute(
        &mut self,
    ) -> Result<EasyLoaderResult<'a, '_>, crate::algorithm::ComputeError> {
        Ok(EasyLoaderResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for EasyLoader<'a, crate::Initialized> {
    type Output = EasyLoader<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("EasyLoader")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct EasyLoaderResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> EasyLoaderResult<'algorithm, 'result> {
    /// Get the `audio` output from the computation result.
    ///
    /// # Description
    ///
    /// the audio signal
    pub fn audio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("audio")?)
    }
}
