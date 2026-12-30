/// This algorithm computes mel bands from an audio frame with the specific
/// parametrization required by the FSD-SINet models.
///
/// References:
///   [1] Fonseca, E., Ferraro, A., & Serra, X. (2021). Improving sound event
/// classification by increasing shift invariance in convolutional neural networks.
/// arXiv preprint arXiv:2107.00623.
///   [2] https://github.com/edufonseca/shift_sec
#[allow(dead_code)]
pub struct TensorflowInputFsdsiNet<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TensorflowInputFsdsiNet<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TensorflowInputFsdsiNet<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TensorflowInputFsdsiNet {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TensorflowInputFsdsiNet<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TensorflowInputFsdsiNetResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(TensorflowInputFsdsiNetResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TensorflowInputFsdsiNet<'a, crate::Initialized> {
    type Output = TensorflowInputFsdsiNet<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TensorflowInputFSDSINet")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TensorflowInputFsdsiNetResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TensorflowInputFsdsiNetResult<'algorithm, 'result> {
    /// Get the `bands` output from the computation result.
    ///
    /// # Description
    ///
    /// the log-compressed mel bands
    pub fn bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bands")?)
    }
}
