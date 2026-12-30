/// This algorithm detects local maxima (peaks) in an array. The algorithm finds
/// positive slopes and detects a peak when the slope changes sign and the peak is
/// above the threshold.
/// It optionally interpolates using parabolic curve fitting.
/// When two consecutive peaks are closer than the `minPeakDistance` parameter, the
/// smallest one is discarded. A value of 0 bypasses this feature.
///
/// Exceptions are thrown if parameter "minPosition" is greater than parameter
/// "maxPosition", also if the size of the input array is less than 2 elements.
///
/// References:
///   [1] Peak Detection,
///   http://ccrma.stanford.edu/~jos/parshl/Peak_Detection_Steps_3.html
#[allow(dead_code)]
pub struct PeakDetection<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PeakDetection<'a, crate::Initialized> {
    /// Sets the `range` parameter.
    ///
    /// the input range
    pub fn range(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("range", value)?;
        Ok(self)
    }
    /// Sets the `minPeakDistance` parameter.
    ///
    /// minimum distance between consecutive peaks (0 to bypass this feature)
    pub fn min_peak_distance(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minPeakDistance", value)?;
        Ok(self)
    }
    /// Sets the `maxPosition` parameter.
    ///
    /// the maximum value of the range to evaluate
    pub fn max_position(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxPosition", value)?;
        Ok(self)
    }
    /// Sets the `minPosition` parameter.
    ///
    /// the minimum value of the range to evaluate
    pub fn min_position(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minPosition", value)?;
        Ok(self)
    }
    /// Sets the `orderBy` parameter.
    ///
    /// the ordering type of the output peaks (ascending by position or descending by
    /// value)
    pub fn order_by(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("orderBy", value)?;
        Ok(self)
    }
    /// Sets the `threshold` parameter.
    ///
    /// peaks below this given threshold are not output
    pub fn threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("threshold", value)?;
        Ok(self)
    }
    /// Sets the `interpolate` parameter.
    ///
    /// boolean flag to enable interpolation
    pub fn interpolate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("interpolate", value)?;
        Ok(self)
    }
    /// Sets the `maxPeaks` parameter.
    ///
    /// the maximum number of returned peaks
    pub fn max_peaks(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxPeaks", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PeakDetection<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PeakDetection {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PeakDetection<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PeakDetectionResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(PeakDetectionResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PeakDetection<'a, crate::Initialized> {
    type Output = PeakDetection<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PeakDetection")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PeakDetectionResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PeakDetectionResult<'algorithm, 'result> {
    /// Get the `amplitudes` output from the computation result.
    ///
    /// # Description
    ///
    /// the amplitudes of the peaks
    pub fn amplitudes(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("amplitudes")?)
    }
    /// Get the `positions` output from the computation result.
    ///
    /// # Description
    ///
    /// the positions of the peaks
    pub fn positions(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("positions")?)
    }
}
