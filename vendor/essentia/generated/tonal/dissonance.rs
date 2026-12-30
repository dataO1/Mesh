/// This algorithm computes the sensory dissonance of an audio signal given
/// its spectral peaks. Sensory dissonance (to be distinguished from musical or
/// theoretical dissonance) measures perceptual roughness of the sound and is based
/// on the roughness of its spectral peaks. Given the spectral peaks, the algorithm
/// estimates total dissonance by summing up the normalized dissonance values for
/// each pair of peaks. These values are computed using dissonance curves, which
/// define dissonace between two spectral peaks according to their frequency and
/// amplitude relations. The dissonance curves are based on perceptual experiments
/// conducted in [1].
/// Exceptions are thrown when the size of the input vectors are not equal or if
/// input frequencies are not ordered ascendantly
/// References:
///   [1] R. Plomp and W. J. M. Levelt, "Tonal Consonance and Critical
///   Bandwidth," The Journal of the Acoustical Society of America, vol. 38,
///   no. 4, pp. 548–560, 1965.
///
///   [2] Critical Band - Handbook for Acoustic Ecology
///   http://www.sfu.ca/sonic-studio/handbook/Critical_Band.html
///
///   [3] Bark Scale -  Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Bark_scale
#[allow(dead_code)]
pub struct Dissonance<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Dissonance<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Dissonance<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Dissonance {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Dissonance<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frequencies`: the frequencies of the spectral peaks (must be sorted by
    /// frequency)
    /// * `magnitudes`: the magnitudes of the spectral peaks (must be sorted by
    /// frequency
    pub fn compute(
        &mut self,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<DissonanceResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frequencies", frequencies)?;
        self.algorithm.set_input("magnitudes", magnitudes)?;
        Ok(DissonanceResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Dissonance<'a, crate::Initialized> {
    type Output = Dissonance<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Dissonance")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct DissonanceResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> DissonanceResult<'algorithm, 'result> {
    /// Get the `dissonance` output from the computation result.
    ///
    /// # Description
    ///
    /// the dissonance of the audio signal (0 meaning completely consonant, and 1
    /// meaning completely dissonant)
    pub fn dissonance(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("dissonance")?)
    }
}
