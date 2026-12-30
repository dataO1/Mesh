/// This algorithm computes the spectral complexity of a spectrum. The spectral
/// complexity is based on the number of peaks in the input spectrum.
///
/// It is recommended that the input "spectrum" be computed by the Spectrum
/// algorithm. The input "spectrum" is passed to the SpectralPeaks algorithm and
/// thus inherits its input requirements and exceptions.
/// References:
///   [1] C. Laurier, O. Meyers, J. Serrà, M. Blech, P. Herrera, and X. Serra,
///   "Indexing music by mood: design and integration of an automatic
///   content-based annotator," Multimedia Tools and Applications, vol. 48,
///   no. 1, pp. 161–184, 2009.
#[allow(dead_code)]
pub struct SpectralComplexity<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SpectralComplexity<'a, crate::Initialized> {
    /// Sets the `magnitudeThreshold` parameter.
    ///
    /// the minimum spectral-peak magnitude that contributes to spectral complexity
    pub fn magnitude_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("magnitudeThreshold", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the audio sampling rate [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SpectralComplexity<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SpectralComplexity {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SpectralComplexity<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SpectralComplexityResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(SpectralComplexityResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SpectralComplexity<'a, crate::Initialized> {
    type Output = SpectralComplexity<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SpectralComplexity")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SpectralComplexityResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SpectralComplexityResult<'algorithm, 'result> {
    /// Get the `spectralComplexity` output from the computation result.
    ///
    /// # Description
    ///
    /// the spectral complexity of the input spectrum
    pub fn spectral_complexity(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectralComplexity")?)
    }
}
