/// This algorithm implements a “true-peak” level meter for clipping detection.
/// According to the ITU-R recommendations, “true-peak” values overcoming the full-
/// scale range are potential sources of “clipping in subsequent processes, such as
/// within particular D/A converters or during sample-rate conversion”.
/// The ITU-R BS.1770-4[1] (by default) and the ITU-R BS.1770-2[2] signal-flows can
/// be used. Go to the references for information about the differences.
/// Only the peaks (if any) exceeding the configurable amplitude threshold are
/// returned.
/// Note: the parameters 'blockDC' and 'emphasise' work only when 'version' is set
/// to 2.
/// References:
///   [1] Series, B. S. (2011). Recommendation  ITU-R  BS.1770-4. Algorithms to
/// measure audio programme loudness and true-peak audio level,
///   https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1770-4-201510-I!!PDF-
/// E.pdf
///   [2] Series, B. S. (2011). Recommendation  ITU-R  BS.1770-2. Algorithms to
/// measure audio programme loudness and true-peak audio level,
///   https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1770-2-201103-S!!PDF-
/// E.pdf
#[allow(dead_code)]
pub struct TruePeakDetector<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TruePeakDetector<'a, crate::Initialized> {
    /// Sets the `blockDC` parameter.
    ///
    /// flag to activate the optional DC blocker
    pub fn block_dc(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("blockDC", value)?;
        Ok(self)
    }
    /// Sets the `threshold` parameter.
    ///
    /// threshold to detect peaks [dB]
    pub fn threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("threshold", value)?;
        Ok(self)
    }
    /// Sets the `version` parameter.
    ///
    /// algorithm version
    pub fn version(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("version", value)?;
        Ok(self)
    }
    /// Sets the `oversamplingFactor` parameter.
    ///
    /// times the signal is oversapled
    pub fn oversampling_factor(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("oversamplingFactor", value)?;
        Ok(self)
    }
    /// Sets the `quality` parameter.
    ///
    /// type of interpolation applied (see libresmple)
    pub fn quality(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("quality", value)?;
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
    /// Sets the `emphasise` parameter.
    ///
    /// flag to activate the optional emphasis filter
    pub fn emphasise(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("emphasise", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TruePeakDetector<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TruePeakDetector {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TruePeakDetector<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TruePeakDetectorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(TruePeakDetectorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TruePeakDetector<'a, crate::Initialized> {
    type Output = TruePeakDetector<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TruePeakDetector")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TruePeakDetectorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TruePeakDetectorResult<'algorithm, 'result> {
    /// Get the `peakLocations` output from the computation result.
    ///
    /// # Description
    ///
    /// the peak locations in the ouput signal
    pub fn peak_locations(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("peakLocations")?)
    }
    /// Get the `output` output from the computation result.
    ///
    /// # Description
    ///
    /// the processed signal
    pub fn output(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("output")?)
    }
}
