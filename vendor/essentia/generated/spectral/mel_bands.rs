/// This algorithm computes energy in mel bands of a spectrum. It applies a
/// frequency-domain filterbank (MFCC FB-40, [1]), which consists of equal area
/// triangular filters spaced according to the mel scale. The filterbank is
/// normalized in such a way that the sum of coefficients for every filter equals
/// one. It is recommended that the input "spectrum" be calculated by the Spectrum
/// algorithm.
///
/// It is required that parameter "highMelFrequencyBound" not be larger
/// than the Nyquist frequency, but must be larger than the parameter,
/// "lowMelFrequencyBound". Also, The input spectrum must contain at least two
/// elements. If any of these requirements are violated, an exception is thrown.
///
/// Note: an exception will be thrown in the case when the number of spectrum bins
/// (FFT size) is insufficient to compute the specified number of mel bands: in
/// such cases the start and end bin of a band can be the same bin or adjacent
/// bins, which will result in zero energy when summing bins for that band. Use zero
/// padding to increase the number of spectrum bins in these cases.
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
pub struct MelBands<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MelBands<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the sample rate
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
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
    /// Sets the `type` parameter.
    ///
    /// 'power' to output squared units, 'magnitude' to keep it as the input
    pub fn type_(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("type", value)?;
        Ok(self)
    }
    /// Sets the `highFrequencyBound` parameter.
    ///
    /// an upper-bound limit for the frequencies to be included in the bands
    pub fn high_frequency_bound(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("highFrequencyBound", value)?;
        Ok(self)
    }
    /// Sets the `log` parameter.
    ///
    /// compute log-energies (log2 (1 + energy))
    pub fn log(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("log", value)?;
        Ok(self)
    }
    /// Sets the `numberBands` parameter.
    ///
    /// the number of output bands
    pub fn number_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberBands", value)?;
        Ok(self)
    }
    /// Sets the `inputSize` parameter.
    ///
    /// the size of the spectrum
    pub fn input_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("inputSize", value)?;
        Ok(self)
    }
    /// Sets the `lowFrequencyBound` parameter.
    ///
    /// a lower-bound limit for the frequencies to be included in the bands
    pub fn low_frequency_bound(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowFrequencyBound", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<MelBands<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(MelBands {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MelBands<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the audio spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<MelBandsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(MelBandsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for MelBands<'a, crate::Initialized> {
    type Output = MelBands<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MelBands")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MelBandsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MelBandsResult<'algorithm, 'result> {
    /// Get the `bands` output from the computation result.
    ///
    /// # Description
    ///
    /// the energy in mel bands
    pub fn bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bands")?)
    }
}
