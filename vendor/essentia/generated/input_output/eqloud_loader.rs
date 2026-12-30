/// This algorithm loads the raw audio data from an audio file, downmixes it to mono
/// and normalizes using replayGain and equal-loudness filter. Audio is resampled
/// in case the given sampling rate does not match the sampling rate of the input
/// signal and normalized by the given replayGain gain. In addition, audio data is
/// filtered through an equal-loudness filter.
///
/// This algorithm uses MonoLoader and thus inherits all of its input requirements
/// and exceptions.
///
/// References:
///   [1] Replay Gain - A Proposed Standard,
///   http://replaygain.hydrogenaudio.org
///   [2] Replay Gain - Equal Loudness Filter,
///   http://replaygain.hydrogenaudio.org/proposal/equal_loudness.html
#[allow(dead_code)]
pub struct EqloudLoader<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> EqloudLoader<'a, crate::Initialized> {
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
    /// Sets the `replayGain` parameter.
    ///
    /// the value of the replayGain [dB] that should be used to normalize the signal
    /// [dB]
    pub fn replay_gain(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("replayGain", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        EqloudLoader<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(EqloudLoader {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> EqloudLoader<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    pub fn compute(
        &mut self,
    ) -> Result<EqloudLoaderResult<'a, '_>, crate::algorithm::ComputeError> {
        Ok(EqloudLoaderResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for EqloudLoader<'a, crate::Initialized> {
    type Output = EqloudLoader<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("EqloudLoader")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct EqloudLoaderResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> EqloudLoaderResult<'algorithm, 'result> {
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
