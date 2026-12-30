/// Performs spectral whitening of spectral peaks of a spectrum. The algorithm works
/// in dB scale, but the conversion is done by the algorithm so input should be
/// in linear scale. The concept of 'whitening' refers to 'white noise' or a non-
/// zero flat spectrum. It first computes a spectral envelope similar to the 'true
/// envelope' in [1], and then modifies the amplitude of each peak relative to the
/// envelope. For example, the predominant peaks will have a value close to 0dB
/// because they are very close to the envelope. On the other hand, minor peaks
/// between significant peaks will have lower amplitudes such as -30dB.
///
/// The input "frequencies" and "magnitudes" can be computed using the SpectralPeaks
/// algorithm.
///
/// An exception is thrown if the input frequency and magnitude input vectors are of
/// different size.
///
/// References:
///   [1] A. Röbel and X. Rodet, "Efficient spectral envelope estimation and its
///   application to pitch shifting and envelope preservation," in International
///   Conference on Digital Audio Effects (DAFx’05), 2005.
#[allow(dead_code)]
pub struct SpectralWhitening<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SpectralWhitening<'a, crate::Initialized> {
    /// Sets the `maxFrequency` parameter.
    ///
    /// max frequency to apply whitening to [Hz]
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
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
        SpectralWhitening<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SpectralWhitening {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SpectralWhitening<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the audio linear spectrum
    /// * `frequencies`: the spectral peaks' linear frequencies
    /// * `magnitudes`: the spectral peaks' linear magnitudes
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SpectralWhiteningResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        self.algorithm.set_input("frequencies", frequencies)?;
        self.algorithm.set_input("magnitudes", magnitudes)?;
        Ok(SpectralWhiteningResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SpectralWhitening<'a, crate::Initialized> {
    type Output = SpectralWhitening<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SpectralWhitening")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SpectralWhiteningResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SpectralWhiteningResult<'algorithm, 'result> {
    /// Get the `magnitudes` output from the computation result.
    ///
    /// # Description
    ///
    /// the whitened spectral peaks' linear magnitudes
    pub fn magnitudes(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("magnitudes")?)
    }
}
