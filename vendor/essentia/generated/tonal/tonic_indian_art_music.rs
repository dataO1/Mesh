/// This algorithm estimates the tonic frequency of the lead artist in Indian art
/// music. It uses multipitch representation of the audio signal (pitch salience)
/// to compute a histogram using which the tonic is identified as one of its peak.
/// The decision is made based on the distance between the prominent peaks, the
/// classification is done using a decision tree. An empty input signal will throw
/// an exception. An exception will also be thrown if no predominant pitch salience
/// peaks are detected within the maxTonicFrequency to minTonicFrequency range.
///
/// References:
///   [1] J. Salamon, S. Gulati, and X. Serra, "A Multipitch Approach to Tonic
///   Identification in Indian Classical Music," in International Society for
///   Music Information Retrieval Conference (ISMIR’12), 2012.
#[allow(dead_code)]
pub struct TonicIndianArtMusic<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TonicIndianArtMusic<'a, crate::Initialized> {
    /// Sets the `binResolution` parameter.
    ///
    /// salience function bin resolution [cents]
    pub fn bin_resolution(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("binResolution", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size for computing pitch saliecnce
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `magnitudeThreshold` parameter.
    ///
    /// peak magnitude threshold (maximum allowed difference from the highest peak in
    /// dBs)
    pub fn magnitude_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("magnitudeThreshold", value)?;
        Ok(self)
    }
    /// Sets the `maxTonicFrequency` parameter.
    ///
    /// the maximum allowed tonic frequency [Hz]
    pub fn max_tonic_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxTonicFrequency", value)?;
        Ok(self)
    }
    /// Sets the `numberSaliencePeaks` parameter.
    ///
    /// number of top peaks of the salience function which should be considered for
    /// constructing histogram
    pub fn number_salience_peaks(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberSaliencePeaks", value)?;
        Ok(self)
    }
    /// Sets the `referenceFrequency` parameter.
    ///
    /// the reference frequency for Hertz to cent convertion [Hz], corresponding to the
    /// 0th cent bin
    pub fn reference_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("referenceFrequency", value)?;
        Ok(self)
    }
    /// Sets the `magnitudeCompression` parameter.
    ///
    /// magnitude compression parameter (=0 for maximum compression, =1 for no
    /// compression)
    pub fn magnitude_compression(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("magnitudeCompression", value)?;
        Ok(self)
    }
    /// Sets the `harmonicWeight` parameter.
    ///
    /// harmonic weighting parameter (weight decay ratio between two consequent
    /// harmonics, =1 for no decay)
    pub fn harmonic_weight(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("harmonicWeight", value)?;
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
    /// Sets the `minTonicFrequency` parameter.
    ///
    /// the minimum allowed tonic frequency [Hz]
    pub fn min_tonic_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minTonicFrequency", value)?;
        Ok(self)
    }
    /// Sets the `numberHarmonics` parameter.
    ///
    /// number of considered hamonics
    pub fn number_harmonics(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberHarmonics", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size with which the pitch salience function was computed
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TonicIndianArtMusic<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TonicIndianArtMusic {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TonicIndianArtMusic<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TonicIndianArtMusicResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(TonicIndianArtMusicResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TonicIndianArtMusic<'a, crate::Initialized> {
    type Output = TonicIndianArtMusic<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TonicIndianArtMusic")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TonicIndianArtMusicResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TonicIndianArtMusicResult<'algorithm, 'result> {
    /// Get the `tonic` output from the computation result.
    ///
    /// # Description
    ///
    /// the estimated tonic frequency [Hz]
    pub fn tonic(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tonic")?)
    }
}
