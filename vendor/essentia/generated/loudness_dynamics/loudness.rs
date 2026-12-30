/// This algorithm computes the loudness of an audio signal defined by Steven's
/// power law. It computes loudness as the energy of the signal raised to the power
/// of 0.67.
///
/// References:
///   [1] Energy (signal processing) - Wikipedia, the free encyclopedia
///   http://en.wikipedia.org/wiki/Energy_%28signal_processing%29
///
///   [2] Stevens' power law - Wikipedia, the free encyclopedia
///   http://en.wikipedia.org/wiki/Stevens%27_power_law
///
///   [3] S. S. Stevens, Psychophysics. Transaction Publishers, 1975.
#[allow(dead_code)]
pub struct Loudness<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Loudness<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Loudness<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Loudness {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Loudness<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<LoudnessResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(LoudnessResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Loudness<'a, crate::Initialized> {
    type Output = Loudness<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Loudness")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LoudnessResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LoudnessResult<'algorithm, 'result> {
    /// Get the `loudness` output from the computation result.
    ///
    /// # Description
    ///
    /// the loudness of the input signal
    pub fn loudness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("loudness")?)
    }
}
