/// This algorithm computes the mel-frequency cepstrum coefficients of a spectrum.
/// As there is no standard implementation, the MFCC-FB40 is used by default:
///   - filterbank of 40 bands from 0 to 11000Hz
///   - take the log value of the spectrum energy in each mel band. Bands energy
/// values below silence threshold will be clipped to its value before computing
/// log-energies
///   - DCT of the 40 bands down to 13 mel coefficients
/// There is a paper describing various MFCC implementations [1].
///
/// The parameters of this algorithm can be configured in order to behave like HTK
/// [3] as follows:
///   - type = 'magnitude'
///   - warpingFormula = 'htkMel'
///   - weighting = 'linear'
///   - highFrequencyBound = 8000
///   - numberBands = 26
///   - numberCoefficients = 13
///   - normalize = 'unit_max'
///   - dctType = 3
///   - logType = 'log'
///   - liftering = 22
///
/// In order to completely behave like HTK the audio signal has to be scaled by 2^15
/// before the processing and if the Windowing and FrameCutter algorithms are used
/// they should also be configured as follows.
///
/// FrameGenerator:
///   - frameSize = 1102
///   - hopSize = 441
///   - startFromZero = True
///   - validFrameThresholdRatio = 1
///
/// Windowing:
///   - type = 'hamming'
///   - size = 1102
///   - zeroPadding = 946
///   - normalized = False
///
/// This algorithm depends on the algorithms MelBands and DCT and therefore
/// inherits their parameter restrictions. An exception is thrown if any of these
/// restrictions are not met. The input "spectrum" is passed to the MelBands
/// algorithm and thus imposes MelBands' input requirements. Exceptions are
/// inherited by MelBands as well as by DCT.
///
/// IDCT can be used to compute smoothed Mel Bands. In order to do this:
///   - compute MFCC
///   - smoothedMelBands = 10^(IDCT(MFCC)/20)
///
/// Note: The second step assumes that 'logType' = 'dbamp' was used to compute
/// MFCCs, otherwise that formula should be changed in order to be consistent.
///
/// References:
///   [1] T. Ganchev, N. Fakotakis, and G. Kokkinakis, "Comparative evaluation
///   of various MFCC implementations on the speaker verification task," in
///   International Conference on Speach and Computer (SPECOM’05), 2005,
///   vol. 1, pp. 191–194.
///
///   [2] Mel-frequency cepstrum - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Mel_frequency_cepstral_coefficient
///
///   [3] Young, S. J., Evermann, G., Gales, M. J. F., Hain, T., Kershaw, D.,
///   Liu, X., … Woodland, P. C. (2009). The HTK Book (for HTK Version 3.4).
///   Construction, (July 2000), 384, https://doi.org/http://htk.eng.cam.ac.uk
///
///   [4] Slaney, M. Auditory Toolbox: A MATLAB Toolbox for Auditory Modeling Work.
///   Technical Report, version 2, Interval Research Corporation, 1998.
#[allow(dead_code)]
pub struct Mfcc<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Mfcc<'a, crate::Initialized> {
    /// Sets the `normalize` parameter.
    ///
    /// spectrum bin weights to use for each mel band: 'unit_max' to make each mel band
    /// vertex equal to 1, 'unit_sum' to make each mel band area equal to 1 summing the
    /// actual weights of spectrum bins, 'unit_area' to make each triangle mel band area
    /// equal to 1 normalizing the weights of each triangle by its bandwidth
    pub fn normalize(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalize", value)?;
        Ok(self)
    }
    /// Sets the `lowFrequencyBound` parameter.
    ///
    /// the lower bound of the frequency range [Hz]
    pub fn low_frequency_bound(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowFrequencyBound", value)?;
        Ok(self)
    }
    /// Sets the `dctType` parameter.
    ///
    /// the DCT type
    pub fn dct_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("dctType", value)?;
        Ok(self)
    }
    /// Sets the `inputSize` parameter.
    ///
    /// the size of input spectrum
    pub fn input_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("inputSize", value)?;
        Ok(self)
    }
    /// Sets the `silenceThreshold` parameter.
    ///
    /// silence threshold for computing log-energy bands
    pub fn silence_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("silenceThreshold", value)?;
        Ok(self)
    }
    /// Sets the `numberCoefficients` parameter.
    ///
    /// the number of output mel coefficients
    pub fn number_coefficients(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberCoefficients", value)?;
        Ok(self)
    }
    /// Sets the `logType` parameter.
    ///
    /// logarithmic compression type. Use 'dbpow' if working with power and 'dbamp' if
    /// working with magnitudes
    pub fn log_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("logType", value)?;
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
    /// Sets the `highFrequencyBound` parameter.
    ///
    /// the upper bound of the frequency range [Hz]
    pub fn high_frequency_bound(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("highFrequencyBound", value)?;
        Ok(self)
    }
    /// Sets the `numberBands` parameter.
    ///
    /// the number of mel-bands in the filter
    pub fn number_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberBands", value)?;
        Ok(self)
    }
    /// Sets the `warpingFormula` parameter.
    ///
    /// The scale implementation type: 'htkMel' scale from the HTK toolkit [2, 3]
    /// (default) or 'slaneyMel' scale from the Auditory toolbox [4]
    pub fn warping_formula(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("warpingFormula", value)?;
        Ok(self)
    }
    /// Sets the `weighting` parameter.
    ///
    /// type of weighting function for determining triangle area
    pub fn weighting(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("weighting", value)?;
        Ok(self)
    }
    /// Sets the `liftering` parameter.
    ///
    /// the liftering coefficient. Use '0' to bypass it
    pub fn liftering(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("liftering", value)?;
        Ok(self)
    }
    /// Sets the `type` parameter.
    ///
    /// use magnitude or power spectrum
    pub fn type_(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("type", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Mfcc<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Mfcc {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Mfcc<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the audio spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<MfccResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(MfccResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Mfcc<'a, crate::Initialized> {
    type Output = Mfcc<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MFCC")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MfccResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MfccResult<'algorithm, 'result> {
    /// Get the `mfcc` output from the computation result.
    ///
    /// # Description
    ///
    /// the mel frequency cepstrum coefficients
    pub fn mfcc(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("mfcc")?)
    }
    /// Get the `bands` output from the computation result.
    ///
    /// # Description
    ///
    /// the energies in mel bands
    pub fn bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bands")?)
    }
}
