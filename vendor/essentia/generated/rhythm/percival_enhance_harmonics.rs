/// This algorithm implements the 'Enhance Harmonics' step as described in [1].Given
/// an input autocorrelation signal, two time-stretched versions of it scaled
/// by factors of 2 and 4 are added to the original.For more details check the
/// referenced paper.
///
/// References:
///   [1] Percival, G., & Tzanetakis, G. (2014). Streamlined tempo estimation based
/// on autocorrelation and cross-correlation with pulses.
///   IEEE/ACM Transactions on Audio, Speech, and Language Processing, 22(12), 1765–
/// 1776.
///
#[allow(dead_code)]
pub struct PercivalEnhanceHarmonics<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PercivalEnhanceHarmonics<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PercivalEnhanceHarmonics<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PercivalEnhanceHarmonics {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PercivalEnhanceHarmonics<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input signal
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PercivalEnhanceHarmonicsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(PercivalEnhanceHarmonicsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PercivalEnhanceHarmonics<'a, crate::Initialized> {
    type Output = PercivalEnhanceHarmonics<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PercivalEnhanceHarmonics")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PercivalEnhanceHarmonicsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PercivalEnhanceHarmonicsResult<'algorithm, 'result> {
    /// Get the `array` output from the computation result.
    ///
    /// # Description
    ///
    /// the input signal with enhanced harmonics
    pub fn array(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("array")?)
    }
}
