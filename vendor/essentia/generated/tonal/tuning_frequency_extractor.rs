/// This algorithm extracts the tuning frequency of an audio signal
#[allow(dead_code)]
pub struct TuningFrequencyExtractor<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TuningFrequencyExtractor<'a, crate::Initialized> {
    /// Sets the `hopSize` parameter.
    ///
    /// the hopsize for computing tuning frequency
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the frameSize for computing tuning frequency
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TuningFrequencyExtractor<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TuningFrequencyExtractor {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TuningFrequencyExtractor<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the audio input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TuningFrequencyExtractorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(TuningFrequencyExtractorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TuningFrequencyExtractor<'a, crate::Initialized> {
    type Output = TuningFrequencyExtractor<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TuningFrequencyExtractor")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TuningFrequencyExtractorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TuningFrequencyExtractorResult<'algorithm, 'result> {
    /// Get the `tuningFrequency` output from the computation result.
    ///
    /// # Description
    ///
    /// the computed tuning frequency
    pub fn tuning_frequency(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tuningFrequency")?)
    }
}
