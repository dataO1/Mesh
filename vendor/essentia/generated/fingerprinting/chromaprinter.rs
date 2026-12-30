/// This algorithm computes the fingerprint of the input signal using Chromaprint
/// algorithm. It is a wrapper of the Chromaprint library [1,2]. The chromaprints
/// are returned as base64-encoded strings.
///
/// References:
///   [1] Chromaprint -- from the Acousticid project,
///   https://acoustid.org/chromaprint
///
///   [2] https://github.com/acoustid/chromaprint
#[allow(dead_code)]
pub struct Chromaprinter<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Chromaprinter<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the input audio sampling rate [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `maxLength` parameter.
    ///
    /// use the first 'maxLength' seconds to compute the chromaprint. 0 to use the full
    /// audio length [s]
    pub fn max_length(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxLength", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Chromaprinter<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Chromaprinter {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Chromaprinter<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ChromaprinterResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(ChromaprinterResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for Chromaprinter<'a, crate::Initialized> {
    type Output = Chromaprinter<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Chromaprinter")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ChromaprinterResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ChromaprinterResult<'algorithm, 'result> {
    /// Get the `fingerprint` output from the computation result.
    ///
    /// # Description
    ///
    /// the chromaprint as a base64-encoded string
    pub fn fingerprint(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("fingerprint")?)
    }
}
