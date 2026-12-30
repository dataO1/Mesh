/// This algorithm computes mel-bands specific to the input of TempoCNN-based
/// models.
///
/// References:
///   [1] Hendrik Schreiber, Meinard Müller, A Single-Step Approach to Musical
/// Tempo Estimation Using a Convolutional Neural Network Proceedings of the 19th
/// International Society for Music Information Retrieval Conference (ISMIR), Paris,
/// France, Sept. 2018.
///   [2] Hendrik Schreiber, Meinard Müller, Musical Tempo and Key Estimation using
/// Convolutional Neural Networks with Directional Filters Proceedings of the Sound
/// and Music Computing Conference (SMC), Málaga, Spain, 2019.
///   [3] Original models and code at https://github.com/hendriks73/tempo-cnn
///   [4] Supported models at https://essentia.upf.edu/models/
#[allow(dead_code)]
pub struct TensorflowInputTempoCnn<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TensorflowInputTempoCnn<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TensorflowInputTempoCnn<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TensorflowInputTempoCnn {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TensorflowInputTempoCnn<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TensorflowInputTempoCnnResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(TensorflowInputTempoCnnResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TensorflowInputTempoCnn<'a, crate::Initialized> {
    type Output = TensorflowInputTempoCnn<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TensorflowInputTempoCNN")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TensorflowInputTempoCnnResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TensorflowInputTempoCnnResult<'algorithm, 'result> {
    /// Get the `bands` output from the computation result.
    ///
    /// # Description
    ///
    /// the mel bands
    pub fn bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bands")?)
    }
}
