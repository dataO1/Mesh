/// This algorithm computes the bark-frequency cepstrum coefficients of a spectrum.
/// Bark bands and their subsequent usage in cepstral analysis have shown to be
/// useful in percussive content [1, 2]
/// This algorithm is implemented using the Bark scaling approach in the Rastamat
/// version of the MFCC algorithm and in a similar manner to the MFCC-FB40 default
/// specs:
///
/// http://www.ee.columbia.edu/ln/rosa/matlab/rastamat/
///   - filterbank of 40 bands from 0 to 11000Hz
///   - take the log value of the spectrum energy in each bark band
///   - DCT of the 40 bands down to 13 mel coefficients
///
/// The parameters of this algorithm can be configured in order to behave like
/// Rastamat [3] as follows:
///   - type = 'power'
///   - weighting = 'linear'
///   - lowFrequencyBound = 0
///   - highFrequencyBound = 8000
///   - numberBands = 26
///   - numberCoefficients = 13
///   - normalize = 'unit_max'
///   - dctType = 3
///   - logType = 'log'
///   - liftering = 22
///
/// In order to completely behave like Rastamat the audio signal has to be scaled by
/// 2^15 before the processing and if the Windowing and FrameCutter algorithms are
/// used they should also be configured as follows.
///
/// FrameGenerator:
///   - frameSize = 1102
///   - hopSize = 441
///   - startFromZero = True
///   - validFrameThresholdRatio = 1
///
/// Windowing:
///   - type = 'hann'
///   - size = 1102
///   - zeroPadding = 946
///   - normalized = False
///
/// This algorithm depends on the algorithms TriangularBarkBands (not the regular
/// BarkBands algo as it is non-configurable) and DCT and therefore inherits their
/// parameter restrictions. An exception is thrown if any of these restrictions are
/// not met. The input "spectrum" is passed to the TriangularBarkBands algorithm and
/// thus imposes TriangularBarkBands' input requirements. Exceptions are inherited
/// by TriangualrBarkBands as well as by DCT.
///
/// References:
///   [1] P. Herrera, A. Dehamel, and F. Gouyon, "Automatic labeling of unpitched
/// percussion sounds in
///   Audio Engineering Society 114th Convention, 2003,
///   [2] W. Brent, "Cepstral Analysis Tools for Percussive Timbre Identification in
///   Proceedings of the 3rd International Pure Data Convention, Sao Paulo, Brazil,
/// 2009,
#[allow(dead_code)]
pub struct Bfcc<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Bfcc<'a, crate::Initialized> {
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
    /// Sets the `normalize` parameter.
    ///
    /// 'unit_max' makes the vertex of all the triangles equal to 1, 'unit_sum' makes
    /// the area of all the triangles equal to 1
    pub fn normalize(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalize", value)?;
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
    /// Sets the `numberBands` parameter.
    ///
    /// the number of bark bands in the filter
    pub fn number_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberBands", value)?;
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
    ) -> Result<Bfcc<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Bfcc {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Bfcc<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the audio spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<BfccResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(BfccResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Bfcc<'a, crate::Initialized> {
    type Output = Bfcc<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BFCC")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BfccResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BfccResult<'algorithm, 'result> {
    /// Get the `bands` output from the computation result.
    ///
    /// # Description
    ///
    /// the energies in bark bands
    pub fn bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bands")?)
    }
    /// Get the `bfcc` output from the computation result.
    ///
    /// # Description
    ///
    /// the bark frequency cepstrum coefficients
    pub fn bfcc(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bfcc")?)
    }
}
