/// This algorithm computes the ratio between the index of the minimum value of the
/// envelope of a signal and the total length of the envelope.
///
/// An exception is thrown if the input envelop is empty.
#[allow(dead_code)]
pub struct MinToTotal<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MinToTotal<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        MinToTotal<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(MinToTotal {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MinToTotal<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `envelope`: the envelope of the signal
    pub fn compute(
        &mut self,
        envelope: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<MinToTotalResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("envelope", envelope)?;
        Ok(MinToTotalResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for MinToTotal<'a, crate::Initialized> {
    type Output = MinToTotal<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MinToTotal")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MinToTotalResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MinToTotalResult<'algorithm, 'result> {
    /// Get the `minToTotal` output from the computation result.
    ///
    /// # Description
    ///
    /// the minimum amplitude position to total length ratio
    pub fn min_to_total(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("minToTotal")?)
    }
}
