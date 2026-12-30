/// This algorithm computes mel-bands specific to the input of MusiCNN-based models.
///
/// References:
///   [1] Pons, J., & Serra, X. (2019). musicnn: Pre-trained convolutional neural
/// networks for music audio tagging. arXiv preprint arXiv:1909.06654.
///
///   [2] Supported models at https://essentia.upf.edu/models/
#[allow(dead_code)]
pub struct TensorflowInputMusiCnn<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TensorflowInputMusiCnn<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TensorflowInputMusiCnn<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TensorflowInputMusiCnn {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TensorflowInputMusiCnn<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TensorflowInputMusiCnnResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(TensorflowInputMusiCnnResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TensorflowInputMusiCnn<'a, crate::Initialized> {
    type Output = TensorflowInputMusiCnn<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TensorflowInputMusiCNN")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TensorflowInputMusiCnnResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TensorflowInputMusiCnnResult<'algorithm, 'result> {
    /// Get the `bands` output from the computation result.
    ///
    /// # Description
    ///
    /// the log compressed mel bands
    pub fn bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bands")?)
    }
}
