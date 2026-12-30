/// This algorithm loads the raw audio data from an audio file and downmixes it to
/// mono. Audio is resampled using Resample in case the given sampling rate does not
/// match the sampling rate of the input signal.
///
/// This algorithm uses AudioLoader and thus inherits all of its input requirements
/// and exceptions.
#[allow(dead_code)]
pub struct MonoLoader<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MonoLoader<'a, crate::Initialized> {
    /// Sets the `resampleQuality` parameter.
    ///
    /// the resampling quality, 0 for best quality, 4 for fast linear approximation
    pub fn resample_quality(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("resampleQuality", value)?;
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
    /// Sets the `sampleRate` parameter.
    ///
    /// the desired output sampling rate [Hz]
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
        MonoLoader<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(MonoLoader {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MonoLoader<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    pub fn compute(
        &mut self,
    ) -> Result<MonoLoaderResult<'a, '_>, crate::algorithm::ComputeError> {
        Ok(MonoLoaderResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for MonoLoader<'a, crate::Initialized> {
    type Output = MonoLoader<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MonoLoader")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MonoLoaderResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MonoLoaderResult<'algorithm, 'result> {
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
