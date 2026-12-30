/// This algorithm estimates multiple pitch values corresponding to the melodic
/// lines present in a polyphonic music signal (for example, string quartet, piano).
/// This implementation is based on the algorithm in [1]: In each frame, a set of
/// possible fundamental frequency candidates is extracted based on the principle
/// of harmonic summation. In an optimization stage, the number of harmonic
/// sources (polyphony) is estimated and the final set of fundamental frequencies
/// determined. In contrast to the pich salience function proposed in [2], this
/// implementation uses the pitch salience function described in [1].
/// The output is a vector for each frame containing the estimated melody pitch
/// values.
///
/// References:
///   [1] A. Klapuri, "Multiple Fundamental Frequency Estimation by Summing Harmonic
///   Amplitudes ", International Society for Music Information Retrieval Conference
///   (2006).
///   [2] J. Salamon and E. Gómez, "Melody extraction from polyphonic music
///   signals using pitch contour characteristics," IEEE Transactions on Audio,
///   Speech, and Language Processing, vol. 20, no. 6, pp. 1759–1770, 2012.
///
#[allow(dead_code)]
pub struct MultiPitchKlapuri<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MultiPitchKlapuri<'a, crate::Initialized> {
    /// Sets the `numberHarmonics` parameter.
    ///
    /// number of considered harmonics
    pub fn number_harmonics(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberHarmonics", value)?;
        Ok(self)
    }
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
    /// Sets the `minFrequency` parameter.
    ///
    /// the minimum allowed frequency for salience function peaks (ignore peaks below)
    /// [Hz]
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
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
    /// Sets the `magnitudeCompression` parameter.
    ///
    /// magnitude compression parameter for the salience function (=0 for maximum
    /// compression, =1 for no compression)
    pub fn magnitude_compression(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("magnitudeCompression", value)?;
        Ok(self)
    }
    /// Sets the `maxFrequency` parameter.
    ///
    /// the maximum allowed frequency for salience function peaks (ignore peaks above)
    /// [Hz]
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
        Ok(self)
    }
    /// Sets the `magnitudeThreshold` parameter.
    ///
    /// spectral peak magnitude threshold (maximum allowed difference from the highest
    /// peak in dBs)
    pub fn magnitude_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("magnitudeThreshold", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        MultiPitchKlapuri<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(MultiPitchKlapuri {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MultiPitchKlapuri<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<MultiPitchKlapuriResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(MultiPitchKlapuriResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for MultiPitchKlapuri<'a, crate::Initialized> {
    type Output = MultiPitchKlapuri<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MultiPitchKlapuri")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MultiPitchKlapuriResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MultiPitchKlapuriResult<'algorithm, 'result> {
    /// Get the `pitch` output from the computation result.
    ///
    /// # Description
    ///
    /// the estimated pitch values [Hz]
    pub fn pitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch")?)
    }
}
