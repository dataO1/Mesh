/// This algorithm extracts key/scale for an audio signal. It computes HPCP frames
/// for the input signal and applies key estimation using the Key algorithm.
///
/// The algorithm allows tuning correction using two complementary methods:
///   - Specify the expected `tuningFrequency` for the HPCP computation. The
/// algorithm will adapt the semitone crossover frequencies for computing the HPCPs
/// accordingly. If not specified, the default tuning is used. Tuning frequency can
/// be estimated in advance using TuningFrequency algorithm.
///   - Apply tuning correction posterior to HPCP computation, based on peaks in the
/// HPCP distribution (`averageDetuningCorrection`). This is possible when hpcpSize
/// > 12.
///
/// For more information, see the HPCP and Key algorithms.
#[allow(dead_code)]
pub struct KeyExtractor<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> KeyExtractor<'a, crate::Initialized> {
    /// Sets the `pcpThreshold` parameter.
    ///
    /// pcp bins below this value are set to 0
    pub fn pcp_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("pcpThreshold", value)?;
        Ok(self)
    }
    /// Sets the `profileType` parameter.
    ///
    /// the type of polyphic profile to use for correlation calculation
    pub fn profile_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("profileType", value)?;
        Ok(self)
    }
    /// Sets the `averageDetuningCorrection` parameter.
    ///
    /// shifts a pcp to the nearest tempered bin
    pub fn average_detuning_correction(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("averageDetuningCorrection", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the framesize for computing tonal features
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `maximumSpectralPeaks` parameter.
    ///
    /// the maximum number of spectral peaks
    pub fn maximum_spectral_peaks(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maximumSpectralPeaks", value)?;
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
    /// Sets the `minFrequency` parameter.
    ///
    /// min frequency to apply whitening to [Hz]
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `spectralPeaksThreshold` parameter.
    ///
    /// the threshold for the spectral peaks
    pub fn spectral_peaks_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("spectralPeaksThreshold", value)?;
        Ok(self)
    }
    /// Sets the `windowType` parameter.
    ///
    /// the window type
    pub fn window_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("windowType", value)?;
        Ok(self)
    }
    /// Sets the `hpcpSize` parameter.
    ///
    /// the size of the output HPCP (must be a positive nonzero multiple of 12)
    pub fn hpcp_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hpcpSize", value)?;
        Ok(self)
    }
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
    /// Sets the `hopSize` parameter.
    ///
    /// the hopsize for computing tonal features
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `tuningFrequency` parameter.
    ///
    /// the tuning frequency of the input signal
    pub fn tuning_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tuningFrequency", value)?;
        Ok(self)
    }
    /// Sets the `weightType` parameter.
    ///
    /// type of weighting function for determining frequency contribution
    pub fn weight_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("weightType", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        KeyExtractor<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(KeyExtractor {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> KeyExtractor<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `audio`: the audio input signal
    pub fn compute(
        &mut self,
        audio: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<KeyExtractorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("audio", audio)?;
        Ok(KeyExtractorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for KeyExtractor<'a, crate::Initialized> {
    type Output = KeyExtractor<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("KeyExtractor")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct KeyExtractorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> KeyExtractorResult<'algorithm, 'result> {
    /// Get the `strength` output from the computation result.
    ///
    /// # Description
    ///
    /// See Key algorithm documentation
    pub fn strength(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("strength")?)
    }
    /// Get the `key` output from the computation result.
    ///
    /// # Description
    ///
    /// See Key algorithm documentation
    pub fn key(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("key")?)
    }
    /// Get the `scale` output from the computation result.
    ///
    /// # Description
    ///
    /// See Key algorithm documentation
    pub fn scale(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("scale")?)
    }
}
