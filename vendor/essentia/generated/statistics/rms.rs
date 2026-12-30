/// This algorithm computes the root mean square (quadratic mean) of an array.
/// RMS is not defined for empty arrays. In such case, an exception will be thrown
/// .
/// References:
///   [1] Root mean square - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Root_mean_square
#[allow(dead_code)]
pub struct Rms<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Rms<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Rms<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Rms {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Rms<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<RmsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(RmsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Rms<'a, crate::Initialized> {
    type Output = Rms<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("RMS")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct RmsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> RmsResult<'algorithm, 'result> {
    /// Get the `rms` output from the computation result.
    ///
    /// # Description
    ///
    /// the root mean square of the input array
    pub fn rms(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("rms")?)
    }
}
