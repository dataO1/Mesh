/// This algorithm classifies the input audio signal as either relaxed (-1),
/// moderate (0), or aggressive (1).
///
/// Quality: outdated (non-reliable, poor accuracy).
///
/// An exception is thrown if empty input is provided because the "intensity" is not
/// defined for that case.
#[allow(dead_code)]
pub struct Intensity<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Intensity<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the input audio sampling rate [Hz]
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
    ) -> Result<Intensity<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Intensity {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Intensity<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<IntensityResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(IntensityResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Intensity<'a, crate::Initialized> {
    type Output = Intensity<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Intensity")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct IntensityResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> IntensityResult<'algorithm, 'result> {
    /// Get the `intensity` output from the computation result.
    ///
    /// # Description
    ///
    /// the intensity value
    pub fn intensity(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("intensity")?)
    }
}
