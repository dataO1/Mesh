/// This algorithm computes the Gammatone-frequency cepstral coefficients of a
/// spectrum. This is an equivalent of MFCCs, but using a gammatone filterbank
/// (ERBBands) scaled on an Equivalent Rectangular Bandwidth (ERB) scale.
///
/// References:
///   [1] Y. Shao, Z. Jin, D. Wang, and S. Srinivasan, "An auditory-based feature
///   for robust speech recognition," in IEEE International Conference on
///   Acoustics, Speech, and Signal Processing (ICASSP’09), 2009,
///   pp. 4625-4628.
#[allow(dead_code)]
pub struct Gfcc<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Gfcc<'a, crate::Initialized> {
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
    /// Sets the `numberCoefficients` parameter.
    ///
    /// the number of output cepstrum coefficients
    pub fn number_coefficients(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberCoefficients", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Gfcc<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Gfcc {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Gfcc<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the audio spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<GfccResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(GfccResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Gfcc<'a, crate::Initialized> {
    type Output = Gfcc<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("GFCC")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct GfccResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> GfccResult<'algorithm, 'result> {
    /// Get the `gfcc` output from the computation result.
    ///
    /// # Description
    ///
    /// the gammatone feature cepstrum coefficients
    pub fn gfcc(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("gfcc")?)
    }
    /// Get the `bands` output from the computation result.
    ///
    /// # Description
    ///
    /// the energies in ERB bands
    pub fn bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bands")?)
    }
}
