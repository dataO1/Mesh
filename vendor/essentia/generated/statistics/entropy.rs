/// This algorithm computes the Shannon entropy of an array. Entropy can be used to
/// quantify the peakiness of a distribution. This has been used for voiced/unvoiced
/// decision in automatic speech recognition.
///
/// Entropy cannot be computed neither on empty arrays nor arrays which contain
/// negative values. In such cases, exceptions will be thrown.
///
/// References:
///   [1] H. Misra, S. Ikbal, H. Bourlard and H. Hermansky, "Spectral entropy
///   based feature for robust ASR," in IEEE International Conference on
///   Acoustics, Speech, and Signal Processing (ICASSP'04).
#[allow(dead_code)]
pub struct Entropy<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Entropy<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Entropy<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Entropy {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Entropy<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array (cannot contain negative values, and must be non-
    /// empty)
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<EntropyResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(EntropyResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Entropy<'a, crate::Initialized> {
    type Output = Entropy<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Entropy")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct EntropyResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> EntropyResult<'algorithm, 'result> {
    /// Get the `entropy` output from the computation result.
    ///
    /// # Description
    ///
    /// the entropy of the input array
    pub fn entropy(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("entropy")?)
    }
}
