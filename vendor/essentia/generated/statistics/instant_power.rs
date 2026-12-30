/// This algorithm computes the instant power of an array. That is, the energy of
/// the array over its size.
///
/// An exception is thrown when input array is empty.
///
/// References:
///   [1] Energy (signal processing) - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Energy_%28signal_processing%29
#[allow(dead_code)]
pub struct InstantPower<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> InstantPower<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        InstantPower<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(InstantPower {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> InstantPower<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<InstantPowerResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(InstantPowerResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for InstantPower<'a, crate::Initialized> {
    type Output = InstantPower<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("InstantPower")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct InstantPowerResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> InstantPowerResult<'algorithm, 'result> {
    /// Get the `power` output from the computation result.
    ///
    /// # Description
    ///
    /// the instant power of the input array
    pub fn power(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("power")?)
    }
}
