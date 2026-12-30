/// This algorithm computes the ratio of the spectral energy in the range
/// [startFrequency, stopFrequency] over the total energy.
///
/// An exception is thrown when startFrequency is larger than stopFrequency
/// or the input spectrum is empty.
///
/// References:
///   [1] Energy (signal processing) - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Energy_%28signal_processing%29
#[allow(dead_code)]
pub struct EnergyBandRatio<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> EnergyBandRatio<'a, crate::Initialized> {
    /// Sets the `stopFrequency` parameter.
    ///
    /// the frequency up to which to sum the energy [Hz]
    pub fn stop_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("stopFrequency", value)?;
        Ok(self)
    }
    /// Sets the `startFrequency` parameter.
    ///
    /// the frequency from which to start summing the energy [Hz]
    pub fn start_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("startFrequency", value)?;
        Ok(self)
    }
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        EnergyBandRatio<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(EnergyBandRatio {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> EnergyBandRatio<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input audio spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<EnergyBandRatioResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(EnergyBandRatioResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for EnergyBandRatio<'a, crate::Initialized> {
    type Output = EnergyBandRatio<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("EnergyBandRatio")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct EnergyBandRatioResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> EnergyBandRatioResult<'algorithm, 'result> {
    /// Get the `energyBandRatio` output from the computation result.
    ///
    /// # Description
    ///
    /// the energy ratio of the specified band over the total energy
    pub fn energy_band_ratio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("energyBandRatio")?)
    }
}
