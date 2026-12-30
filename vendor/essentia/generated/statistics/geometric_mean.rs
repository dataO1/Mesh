/// This algorithm computes the geometric mean of an array of positive values.
///
/// An exception is thrown if the input array does not contain strictly positive
/// numbers or the array is empty.
///
/// References:
///   [1] Energy (signal processing) - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Energy_%28signal_processing%29
///
///   [2] Geometric Mean -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/GeometricMean.html
#[allow(dead_code)]
pub struct GeometricMean<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> GeometricMean<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        GeometricMean<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(GeometricMean {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> GeometricMean<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<GeometricMeanResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(GeometricMeanResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for GeometricMean<'a, crate::Initialized> {
    type Output = GeometricMean<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("GeometricMean")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct GeometricMeanResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> GeometricMeanResult<'algorithm, 'result> {
    /// Get the `geometricMean` output from the computation result.
    ///
    /// # Description
    ///
    /// the geometric mean of the input array
    pub fn geometric_mean(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("geometricMean")?)
    }
}
