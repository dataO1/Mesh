/// This algorithm downmixes the signal into a single channel given a stereo signal.
/// If the signal was already a monoaural, it is left unchanged.
///
/// References:
///   [1] downmixing - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Downmixing
#[allow(dead_code)]
pub struct MonoMixer<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MonoMixer<'a, crate::Initialized> {
    /// Sets the `type` parameter.
    ///
    /// the type of downmixing performed
    pub fn type_(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("type", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<MonoMixer<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(MonoMixer {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MonoMixer<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `number_channels`: the number of channels of the input signal
    /// * `audio`: the input stereo signal
    pub fn compute(
        &mut self,
        number_channels: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
        audio: impl crate::data::TryIntoDataContainer<crate::phantom::VectorStereoSample>,
    ) -> Result<MonoMixerResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("number_channels", number_channels)?;
        self.algorithm.set_input("audio", audio)?;
        Ok(MonoMixerResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for MonoMixer<'a, crate::Initialized> {
    type Output = MonoMixer<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MonoMixer")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MonoMixerResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MonoMixerResult<'algorithm, 'result> {
    /// Get the `audio` output from the computation result.
    ///
    /// # Description
    ///
    /// the downmixed signal
    pub fn audio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("audio")?)
    }
}
