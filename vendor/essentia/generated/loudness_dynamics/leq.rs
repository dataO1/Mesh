/// This algorithm computes the Equivalent sound level (Leq) of an audio signal. The
/// Leq measure can be derived from the Revised Low-frequency B-weighting (RLB) or
/// from the raw signal as described in [1]. If the signal contains no energy, Leq
/// defaults to essentias definition of silence which is -90dB.
/// This algorithm will throw an exception on empty input.
///
/// References:
///   [1] G. A. Soulodre, "Evaluation of Objective Loudness Meters," in
///   The 116th AES Convention, 2004.
#[allow(dead_code)]
pub struct Leq<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Leq<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Leq<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Leq {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Leq<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal (must be non-empty)
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<LeqResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(LeqResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Leq<'a, crate::Initialized> {
    type Output = Leq<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Leq")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LeqResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LeqResult<'algorithm, 'result> {
    /// Get the `leq` output from the computation result.
    ///
    /// # Description
    ///
    /// the equivalent sound level estimate [dB]
    pub fn leq(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("leq")?)
    }
}
