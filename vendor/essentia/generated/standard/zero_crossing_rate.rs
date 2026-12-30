/// This algorithm computes the zero-crossing rate of an audio signal. It is the
/// number of sign changes between consecutive signal values divided by the total
/// number of values. Noisy signals tend to have higher zero-crossing rate.
/// In order to avoid small variations around zero caused by noise, a threshold
/// around zero is given to consider a valid zerocrosing whenever the boundary is
/// crossed.
///
/// Empty input signals will raise an exception.
///
/// References:
///   [1] Zero Crossing - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Zero-crossing_rate
///
///   [2] G. Peeters, "A large set of audio features for sound description
///   (similarity and classification) in the CUIDADO project," CUIDADO I.S.T.
///   Project Report, 2004
#[allow(dead_code)]
pub struct ZeroCrossingRate<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> ZeroCrossingRate<'a, crate::Initialized> {
    /// Sets the `threshold` parameter.
    ///
    /// the threshold which will be taken as the zero axis in both positive and negative
    /// sign
    pub fn threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("threshold", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        ZeroCrossingRate<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(ZeroCrossingRate {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> ZeroCrossingRate<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ZeroCrossingRateResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(ZeroCrossingRateResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for ZeroCrossingRate<'a, crate::Initialized> {
    type Output = ZeroCrossingRate<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("ZeroCrossingRate")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ZeroCrossingRateResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ZeroCrossingRateResult<'algorithm, 'result> {
    /// Get the `zeroCrossingRate` output from the computation result.
    ///
    /// # Description
    ///
    /// the zero-crossing rate
    pub fn zero_crossing_rate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("zeroCrossingRate")?)
    }
}
