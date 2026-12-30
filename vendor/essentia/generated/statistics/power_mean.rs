/// This algorithm computes the power mean of an array. It accepts one parameter,
/// p, which is the power (or order or degree) of the Power Mean. Note that if p=-1,
/// the Power Mean is equal to the Harmonic Mean, if p=0, the Power Mean is equal to
/// the Geometric Mean, if p=1, the Power Mean is equal to the Arithmetic Mean, if
/// p=2, the Power Mean is equal to the Root Mean Square.
///
/// Exceptions are thrown if input array either is empty or it contains non positive
/// numbers.
///
/// References:
///   [1] Power Mean -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/PowerMean.html
///   [2] Generalized mean - Wikipedia, the free encyclopedia,
///   https://en.wikipedia.org/wiki/Generalized_mean
#[allow(dead_code)]
pub struct PowerMean<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PowerMean<'a, crate::Initialized> {
    /// Sets the `power` parameter.
    ///
    /// the power to which to elevate each element before taking the mean
    pub fn power(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("power", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<PowerMean<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(PowerMean {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PowerMean<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array (must contain only positive real numbers)
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PowerMeanResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(PowerMeanResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for PowerMean<'a, crate::Initialized> {
    type Output = PowerMean<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PowerMean")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PowerMeanResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PowerMeanResult<'algorithm, 'result> {
    /// Get the `powerMean` output from the computation result.
    ///
    /// # Description
    ///
    /// the power mean of the input array
    pub fn power_mean(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("powerMean")?)
    }
}
