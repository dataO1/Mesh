/// This algorithm computes the SNR of the input audio in a frame-wise manner.
///
/// The algorithm assumes that:
///
/// - The noise is gaussian.
/// - There is a region of noise (without signal) at the beginning of the stream in
/// order to estimate the PSD of the noise [1].
///
/// Once the noise PSD is estimated, the algorithm relies on the Ephraim-Malah [2]
/// recursion to estimate the SNR for each frequency bin.
///
/// The algorithm also returns an overall (a single value for the whole spectrum)
/// SNR estimation and an averaged overall SNR estimation using Exponential Moving
/// Average filtering.
///
/// This algorithm throws a warning if less than 15 frames are used to estimate the
/// noise PSD.
///
/// References:
///
/// 1. Vaseghi, S. V. (2008). Advanced digital signal processing and noise
/// reduction. John Wiley & Sons. Page 336.
///
/// 2. Ephraim, Y., & Malah, D. (1984). Speech enhancement using a minimum-mean
/// square error short-time spectral amplitude estimator. IEEE Transactions on
/// acoustics, speech, and signal processing, 32(6), 1109-1121.
///
#[allow(dead_code)]
pub struct Snr<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Snr<'a, crate::Initialized> {
    /// Sets the `MAAlpha` parameter.
    ///
    /// Alpha coefficient for the EMA SNR estimation [2]
    pub fn ma_alpha(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("MAAlpha", value)?;
        Ok(self)
    }
    /// Sets the `MMSEAlpha` parameter.
    ///
    /// Alpha coefficient for the MMSE estimation [1].
    pub fn mmse_alpha(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("MMSEAlpha", value)?;
        Ok(self)
    }
    /// Sets the `NoiseAlpha` parameter.
    ///
    /// Alpha coefficient for the EMA noise estimation [2]
    pub fn noise_alpha(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("NoiseAlpha", value)?;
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
    /// Sets the `frameSize` parameter.
    ///
    /// the size of the input frame
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `noiseThreshold` parameter.
    ///
    /// Threshold to detect frames without signal
    pub fn noise_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("noiseThreshold", value)?;
        Ok(self)
    }
    /// Sets the `useBroadbadNoiseCorrection` parameter.
    ///
    /// flag to apply the -10 * log10(BW) broadband noise correction factor
    pub fn use_broadbad_noise_correction(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("useBroadbadNoiseCorrection", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Snr<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Snr {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Snr<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SnrResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(SnrResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Snr<'a, crate::Initialized> {
    type Output = Snr<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SNR")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SnrResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SnrResult<'algorithm, 'result> {
    /// Get the `instantSNR` output from the computation result.
    ///
    /// # Description
    ///
    /// SNR value for the the current frame
    pub fn instant_snr(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("instantSNR")?)
    }
    /// Get the `averagedSNR` output from the computation result.
    ///
    /// # Description
    ///
    /// averaged SNR through an Exponential Moving Average filter
    pub fn averaged_snr(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("averagedSNR")?)
    }
    /// Get the `spectralSNR` output from the computation result.
    ///
    /// # Description
    ///
    /// instant SNR for each frequency bin
    pub fn spectral_snr(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectralSNR")?)
    }
}
