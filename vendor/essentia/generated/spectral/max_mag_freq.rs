/// This algorithm computes the frequency with the largest magnitude in a spectrum.
/// Note that a spectrum must contain at least two elements otherwise an exception
/// is thrown
#[allow(dead_code)]
pub struct MaxMagFreq<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MaxMagFreq<'a, crate::Initialized> {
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
        MaxMagFreq<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(MaxMagFreq {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MaxMagFreq<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input spectrum (must have more than 1 element)
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<MaxMagFreqResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(MaxMagFreqResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for MaxMagFreq<'a, crate::Initialized> {
    type Output = MaxMagFreq<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MaxMagFreq")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MaxMagFreqResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MaxMagFreqResult<'algorithm, 'result> {
    /// Get the `maxMagFreq` output from the computation result.
    ///
    /// # Description
    ///
    /// the frequency with the largest magnitude [Hz]
    pub fn max_mag_freq(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("maxMagFreq")?)
    }
}
