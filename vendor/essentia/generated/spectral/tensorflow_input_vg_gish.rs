/// This algorithm computes mel-bands specific to the input of VGGish-based models.
///
/// References:
///   [1] Gemmeke, J. et. al., AudioSet: An ontology and human-labelled dataset for
/// audio events, ICASSP 2017
///
///   [2] Hershey, S. et. al., CNN Architectures for Large-Scale Audio
/// Classification, ICASSP 2017
///
///   [3] Supported models at https://essentia.upf.edu/models/
#[allow(dead_code)]
pub struct TensorflowInputVgGish<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TensorflowInputVgGish<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TensorflowInputVgGish<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TensorflowInputVgGish {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TensorflowInputVgGish<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TensorflowInputVgGishResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(TensorflowInputVgGishResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TensorflowInputVgGish<'a, crate::Initialized> {
    type Output = TensorflowInputVgGish<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TensorflowInputVGGish")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TensorflowInputVgGishResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TensorflowInputVgGishResult<'algorithm, 'result> {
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
