/// This algorithm implements the 'Evaluate Pulse Trains' step as described in
/// [1].Given an input onset detection function (ODF, called "onset strength
/// signal", OSS, in the original paper) and a number of candidate BPM peak
/// positions, the ODF is correlated with ideal expected pulse trains (for each
/// candidate tempo lag) shifted in time by different amounts.The candidate tempo
/// lag that generates a periodic pulse train with the best correlation to the ODF
/// is returned as the best tempo estimate.
/// For more details check the referenced paper.Please note that in the original
/// paper, the term OSS (Onset Strength Signal) is used instead of ODF.
///
/// References:
///   [1] Percival, G., & Tzanetakis, G. (2014). Streamlined tempo estimation based
/// on autocorrelation and cross-correlation with pulses.
///   IEEE/ACM Transactions on Audio, Speech, and Language Processing, 22(12), 1765–
/// 1776.
///
#[allow(dead_code)]
pub struct PercivalEvaluatePulseTrains<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PercivalEvaluatePulseTrains<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PercivalEvaluatePulseTrains<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PercivalEvaluatePulseTrains {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PercivalEvaluatePulseTrains<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `oss`: onset strength signal (or other novelty curve)
    /// * `positions`: peak positions of BPM candidates
    pub fn compute(
        &mut self,
        oss: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        positions: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<
        PercivalEvaluatePulseTrainsResult<'a, '_>,
        crate::algorithm::ComputeError,
    > {
        self.algorithm.set_input("oss", oss)?;
        self.algorithm.set_input("positions", positions)?;
        Ok(PercivalEvaluatePulseTrainsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PercivalEvaluatePulseTrains<'a, crate::Initialized> {
    type Output = PercivalEvaluatePulseTrains<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PercivalEvaluatePulseTrains")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PercivalEvaluatePulseTrainsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PercivalEvaluatePulseTrainsResult<'algorithm, 'result> {
    /// Get the `lag` output from the computation result.
    ///
    /// # Description
    ///
    /// best tempo lag estimate
    pub fn lag(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("lag")?)
    }
}
