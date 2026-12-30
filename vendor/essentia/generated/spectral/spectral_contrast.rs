/// This algorithm computes the Spectral Contrast feature of a spectrum. It is based
/// on the Octave Based Spectral Contrast feature as described in [1]. The version
/// implemented here is a modified version to improve discriminative power and
/// robustness. The modifications are described in [2].
///
/// References:
///   [1] D.-N. Jiang, L. Lu, H.-J. Zhang, J.-H. Tao, and L.-H. Cai, "Music type
///   classification by spectral contrast feature," in IEEE International
///   Conference on Multimedia and Expo (ICME’02), 2002, vol. 1, pp. 113–116.
///
///   [2] V. Akkermans, J. Serrà, and P. Herrera, "Shape-based spectral contrast
///   descriptor," in Sound and Music Computing Conference (SMC’09), 2009,
///   pp. 143–148.
#[allow(dead_code)]
pub struct SpectralContrast<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SpectralContrast<'a, crate::Initialized> {
    /// Sets the `highFrequencyBound` parameter.
    ///
    /// the upper bound of the highest band
    pub fn high_frequency_bound(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("highFrequencyBound", value)?;
        Ok(self)
    }
    /// Sets the `staticDistribution` parameter.
    ///
    /// the ratio of the bins to distribute equally
    pub fn static_distribution(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("staticDistribution", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the size of the fft frames
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `neighbourRatio` parameter.
    ///
    /// the ratio of the bins in the sub band used to calculate the peak and valley
    pub fn neighbour_ratio(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("neighbourRatio", value)?;
        Ok(self)
    }
    /// Sets the `numberBands` parameter.
    ///
    /// the number of bands in the filter
    pub fn number_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberBands", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `lowFrequencyBound` parameter.
    ///
    /// the lower bound of the lowest band
    pub fn low_frequency_bound(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowFrequencyBound", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SpectralContrast<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SpectralContrast {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SpectralContrast<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the audio spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SpectralContrastResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(SpectralContrastResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SpectralContrast<'a, crate::Initialized> {
    type Output = SpectralContrast<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SpectralContrast")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SpectralContrastResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SpectralContrastResult<'algorithm, 'result> {
    /// Get the `spectralContrast` output from the computation result.
    ///
    /// # Description
    ///
    /// the spectral contrast coefficients
    pub fn spectral_contrast(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectralContrast")?)
    }
    /// Get the `spectralValley` output from the computation result.
    ///
    /// # Description
    ///
    /// the magnitudes of the valleys
    pub fn spectral_valley(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectralValley")?)
    }
}
