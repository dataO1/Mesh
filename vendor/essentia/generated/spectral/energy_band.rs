/// This algorithm computes energy in a given frequency band of a spectrum including
/// both start and stop cutoff frequencies.
/// Note that exceptions will be thrown when input spectrum is empty and if
/// startCutoffFrequency is greater than stopCutoffFrequency.
///
/// References:
///   [1] Energy (signal processing) - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Energy_(signal_processing)
#[allow(dead_code)]
pub struct EnergyBand<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> EnergyBand<'a, crate::Initialized> {
    /// Sets the `startCutoffFrequency` parameter.
    ///
    /// the start frequency from which to sum the energy [Hz]
    pub fn start_cutoff_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("startCutoffFrequency", value)?;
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
    /// Sets the `stopCutoffFrequency` parameter.
    ///
    /// the stop frequency to which to sum the energy [Hz]
    pub fn stop_cutoff_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("stopCutoffFrequency", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        EnergyBand<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(EnergyBand {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> EnergyBand<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input frequency spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<EnergyBandResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(EnergyBandResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for EnergyBand<'a, crate::Initialized> {
    type Output = EnergyBand<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("EnergyBand")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct EnergyBandResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> EnergyBandResult<'algorithm, 'result> {
    /// Get the `energyBand` output from the computation result.
    ///
    /// # Description
    ///
    /// the energy in the frequency band
    pub fn energy_band(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("energyBand")?)
    }
}
