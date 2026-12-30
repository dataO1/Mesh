/// This algorithm computes the energy of an array.
///
/// The input array should not be empty or an exception will be thrown.
///
/// References:
///   [1] Energy (signal processing) - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Energy_%28signal_processing%29
#[allow(dead_code)]
pub struct Energy<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Energy<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Energy<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Energy {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Energy<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<EnergyResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(EnergyResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Energy<'a, crate::Initialized> {
    type Output = Energy<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Energy")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct EnergyResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> EnergyResult<'algorithm, 'result> {
    /// Get the `energy` output from the computation result.
    ///
    /// # Description
    ///
    /// the energy of the input array
    pub fn energy(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("energy")?)
    }
}
