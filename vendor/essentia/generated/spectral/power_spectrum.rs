/// This algorithm computes the power spectrum of an array of Reals. The resulting
/// power spectrum has a size which is half the size of the input array plus one.
/// Bins contain squared magnitude values.
///
/// References:
///   [1] Power Spectrum - from Wolfram MathWorld,
///   http://mathworld.wolfram.com/PowerSpectrum.html
#[allow(dead_code)]
pub struct PowerSpectrum<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PowerSpectrum<'a, crate::Initialized> {
    /// Sets the `size` parameter.
    ///
    /// the expected size of the input frame (this is purely optional and only targeted
    /// at optimizing the creation time of the FFT object)
    pub fn size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("size", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PowerSpectrum<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PowerSpectrum {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PowerSpectrum<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PowerSpectrumResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(PowerSpectrumResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PowerSpectrum<'a, crate::Initialized> {
    type Output = PowerSpectrum<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PowerSpectrum")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PowerSpectrumResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PowerSpectrumResult<'algorithm, 'result> {
    /// Get the `powerSpectrum` output from the computation result.
    ///
    /// # Description
    ///
    /// power spectrum of the input signal
    pub fn power_spectrum(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("powerSpectrum")?)
    }
}
