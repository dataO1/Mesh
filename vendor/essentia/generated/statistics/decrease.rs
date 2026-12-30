/// This algorithm computes the decrease of an array defined as the linear
/// regression coefficient. The range parameter is used to normalize the result.
/// For a spectral centroid, the range should be equal to Nyquist and for an audio
/// centroid the range should be equal to (audiosize - 1) / samplerate.
/// The size of the input array must be at least two elements for "decrease" to be
/// computed, otherwise an exception is thrown.
/// References:
///   [1] Least Squares Fitting -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/LeastSquaresFitting.html
#[allow(dead_code)]
pub struct Decrease<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Decrease<'a, crate::Initialized> {
    /// Sets the `range` parameter.
    ///
    /// the range of the input array, used for normalizing the results
    pub fn range(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("range", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Decrease<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Decrease {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Decrease<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<DecreaseResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(DecreaseResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Decrease<'a, crate::Initialized> {
    type Output = Decrease<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Decrease")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct DecreaseResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> DecreaseResult<'algorithm, 'result> {
    /// Get the `decrease` output from the computation result.
    ///
    /// # Description
    ///
    /// the decrease of the input array
    pub fn decrease(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("decrease")?)
    }
}
