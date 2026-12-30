/// This algorithm extracts a set of level spectral features for which it is
/// recommended to apply a preliminary equal-loudness filter over an input audio
/// signal (according to the internal evaluations conducted at Music Technology
/// Group). To this end, you are expected to provide the output of EqualLoudness
/// algorithm as an input for this algorithm. Still, you are free to provide an
/// unprocessed audio input in the case you want to compute these features without
/// equal-loudness filter.
///
/// Note that at present we do not dispose any reference to justify the necessity
/// of equal-loudness filter. Our recommendation is grounded on internal evaluations
/// conducted at Music Technology Group that have shown the increase in numeric
/// robustness as a function of the audio encoders used (mp3, ogg, ...) for these
/// features.
#[allow(dead_code)]
pub struct LowLevelSpectralEqloudExtractor<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> LowLevelSpectralEqloudExtractor<'a, crate::Initialized> {
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size for computing low level features
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size for computing low level features
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the audio sampling rate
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
        LowLevelSpectralEqloudExtractor<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(LowLevelSpectralEqloudExtractor {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> LowLevelSpectralEqloudExtractor<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<
        LowLevelSpectralEqloudExtractorResult<'a, '_>,
        crate::algorithm::ComputeError,
    > {
        self.algorithm.set_input("signal", signal)?;
        Ok(LowLevelSpectralEqloudExtractorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for LowLevelSpectralEqloudExtractor<'a, crate::Initialized> {
    type Output = LowLevelSpectralEqloudExtractor<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("LowLevelSpectralEqloudExtractor")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LowLevelSpectralEqloudExtractorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LowLevelSpectralEqloudExtractorResult<'algorithm, 'result> {
    /// Get the `spectral_centroid` output from the computation result.
    ///
    /// # Description
    ///
    /// See Centroid algorithm documentation
    pub fn spectral_centroid(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_centroid")?)
    }
    /// Get the `sccoeffs` output from the computation result.
    ///
    /// # Description
    ///
    /// See SpectralContrast algorithm documentation
    pub fn sccoeffs(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("sccoeffs")?)
    }
    /// Get the `spectral_kurtosis` output from the computation result.
    ///
    /// # Description
    ///
    /// See DistributionShape algorithm documentation
    pub fn spectral_kurtosis(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_kurtosis")?)
    }
    /// Get the `spectral_skewness` output from the computation result.
    ///
    /// # Description
    ///
    /// See DistributionShape algorithm documentation
    pub fn spectral_skewness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_skewness")?)
    }
    /// Get the `spectral_spread` output from the computation result.
    ///
    /// # Description
    ///
    /// See DistributionShape algorithm documentation
    pub fn spectral_spread(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_spread")?)
    }
    /// Get the `dissonance` output from the computation result.
    ///
    /// # Description
    ///
    /// See Dissonance algorithm documentation
    pub fn dissonance(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("dissonance")?)
    }
    /// Get the `scvalleys` output from the computation result.
    ///
    /// # Description
    ///
    /// See SpectralContrast algorithm documentation
    pub fn scvalleys(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("scvalleys")?)
    }
}
