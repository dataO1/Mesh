/// This algorithm computes the ratio between the index of the maximum value of the
/// envelope of a signal and the total length of the envelope. This ratio shows how
/// much the maximum amplitude is off-center. Its value is close to 0 if the maximum
/// is close to the beginning (e.g. Decrescendo or Impulsive sounds), close to 0.5
/// if it is close to the middle (e.g. Delta sounds) and close to 1 if it is close
/// to the end of the sound (e.g. Crescendo sounds). This algorithm is intended to
/// be fed by the output of the Envelope algorithm
///
/// MaxToTotal will throw an exception if the input envelope is empty.
#[allow(dead_code)]
pub struct MaxToTotal<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MaxToTotal<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        MaxToTotal<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(MaxToTotal {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MaxToTotal<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `envelope`: the envelope of the signal
    pub fn compute(
        &mut self,
        envelope: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<MaxToTotalResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("envelope", envelope)?;
        Ok(MaxToTotalResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for MaxToTotal<'a, crate::Initialized> {
    type Output = MaxToTotal<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MaxToTotal")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MaxToTotalResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MaxToTotalResult<'algorithm, 'result> {
    /// Get the `maxToTotal` output from the computation result.
    ///
    /// # Description
    ///
    /// the maximum amplitude position to total length ratio
    pub fn max_to_total(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("maxToTotal")?)
    }
}
