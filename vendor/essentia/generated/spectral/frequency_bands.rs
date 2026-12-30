/// This algorithm computes energy in rectangular frequency bands of a spectrum.
/// The bands are non-overlapping. For each band the power-spectrum (mag-squared)
/// is summed.
///
/// Parameter "frequencyBands" must contain at least 2 frequencies, they all must
/// be positive and must be ordered ascentdantly, otherwise an exception will be
/// thrown. FrequencyBands is only defined for spectra, which size is greater than
/// 1.
///
/// References:
///   [1] Frequency Range - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Frequency_band
///
///   [2] Band - Handbook For Acoustic Ecology,
///   http://www.sfu.ca/sonic-studio/handbook/Band.html
#[allow(dead_code)]
pub struct FrequencyBands<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> FrequencyBands<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `frequencyBands` parameter.
    ///
    /// list of frequency ranges in to which the spectrum is divided (these must be in
    /// ascending order and connot contain duplicates)
    pub fn frequency_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frequencyBands", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        FrequencyBands<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(FrequencyBands {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> FrequencyBands<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input spectrum (must be greater than size one)
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<FrequencyBandsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(FrequencyBandsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for FrequencyBands<'a, crate::Initialized> {
    type Output = FrequencyBands<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("FrequencyBands")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FrequencyBandsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FrequencyBandsResult<'algorithm, 'result> {
    /// Get the `bands` output from the computation result.
    ///
    /// # Description
    ///
    /// the energy in each band
    pub fn bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bands")?)
    }
}
