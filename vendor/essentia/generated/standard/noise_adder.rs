/// This algorithm adds noise to an input signal. The average energy of the noise
/// in dB is defined by the level parameter, and is generated using the Mersenne
/// Twister random number generator.
///
/// References:
///   [1] Mersenne Twister: A random number generator (since 1997/10),
///   http://www.math.sci.hiroshima-u.ac.jp/~m-mat/MT/emt.html
///
///   [2] Mersenne twister - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Mersenne_twister
#[allow(dead_code)]
pub struct NoiseAdder<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> NoiseAdder<'a, crate::Initialized> {
    /// Sets the `fixSeed` parameter.
    ///
    /// if true, 0 is used as the seed for generating random values
    pub fn fix_seed(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("fixSeed", value)?;
        Ok(self)
    }
    /// Sets the `level` parameter.
    ///
    /// power level of the noise generator [dB]
    pub fn level(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("level", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        NoiseAdder<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(NoiseAdder {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> NoiseAdder<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<NoiseAdderResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(NoiseAdderResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for NoiseAdder<'a, crate::Initialized> {
    type Output = NoiseAdder<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("NoiseAdder")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct NoiseAdderResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> NoiseAdderResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the output signal with the added noise
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
