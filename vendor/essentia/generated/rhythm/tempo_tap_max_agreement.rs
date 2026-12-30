/// This algorithm outputs beat positions and confidence of their estimation based
/// on the maximum mutual agreement between beat candidates estimated by different
/// beat trackers (or using different features).
///
/// Note that the input tick times should be in ascending order and that they cannot
/// contain negative values otherwise an exception will be thrown.
///
/// References:
///   [1] J. R. Zapata, A. Holzapfel, M. E. Davies, J. L. Oliveira, and
///   F. Gouyon, "Assigning a confidence threshold on automatic beat annotation
///   in large datasets," in International Society for Music Information
///   Retrieval Conference (ISMIR’12), 2012.
///
///   [2] A. Holzapfel, M. E. Davies, J. R. Zapata, J. L. Oliveira, and
///   F. Gouyon, "Selective sampling for beat tracking evaluation," IEEE
///   Transactions on Audio, Speech, and Language Processing, vol. 13, no. 9,
///   pp. 2539-2548, 2012.
#[allow(dead_code)]
pub struct TempoTapMaxAgreement<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TempoTapMaxAgreement<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TempoTapMaxAgreement<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TempoTapMaxAgreement {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TempoTapMaxAgreement<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `tick_candidates`: the tick candidates estimated using different beat trackers
    /// (or features) [s]
    pub fn compute(
        &mut self,
        tick_candidates: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<TempoTapMaxAgreementResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("tick_candidates", tick_candidates)?;
        Ok(TempoTapMaxAgreementResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TempoTapMaxAgreement<'a, crate::Initialized> {
    type Output = TempoTapMaxAgreement<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TempoTapMaxAgreement")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TempoTapMaxAgreementResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TempoTapMaxAgreementResult<'algorithm, 'result> {
    /// Get the `confidence` output from the computation result.
    ///
    /// # Description
    ///
    /// confidence with which the ticks were detected [0, 5.32]
    pub fn confidence(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("confidence")?)
    }
    /// Get the `ticks` output from the computation result.
    ///
    /// # Description
    ///
    /// the list of resulting ticks [s]
    pub fn ticks(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ticks")?)
    }
}
