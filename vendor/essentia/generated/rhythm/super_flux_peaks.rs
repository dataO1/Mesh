/// This algorithm detects peaks of an onset detection function computed by the
/// SuperFluxNovelty algorithm. See SuperFluxExtractor for more details.
#[allow(dead_code)]
pub struct SuperFluxPeaks<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SuperFluxPeaks<'a, crate::Initialized> {
    /// Sets the `threshold` parameter.
    ///
    /// threshold for peak peaking with respect to the difference between novelty_signal
    /// and average_signal (for onsets in ambient noise)
    pub fn threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("threshold", value)?;
        Ok(self)
    }
    /// Sets the `frameRate` parameter.
    ///
    /// frameRate
    pub fn frame_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameRate", value)?;
        Ok(self)
    }
    /// Sets the `ratioThreshold` parameter.
    ///
    /// ratio threshold for peak picking with respect to novelty_signal/novelty_average
    /// rate, use 0 to disable it (for low-energy onsets)
    pub fn ratio_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("ratioThreshold", value)?;
        Ok(self)
    }
    /// Sets the `combine` parameter.
    ///
    /// time threshold for double onsets detections (ms)
    pub fn combine(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("combine", value)?;
        Ok(self)
    }
    /// Sets the `pre_avg` parameter.
    ///
    /// look back duration for moving average filter [ms]
    pub fn pre_avg(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("pre_avg", value)?;
        Ok(self)
    }
    /// Sets the `pre_max` parameter.
    ///
    /// look back duration for moving maximum filter [ms]
    pub fn pre_max(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("pre_max", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SuperFluxPeaks<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SuperFluxPeaks {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SuperFluxPeaks<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `novelty`: the input onset detection function
    pub fn compute(
        &mut self,
        novelty: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SuperFluxPeaksResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("novelty", novelty)?;
        Ok(SuperFluxPeaksResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SuperFluxPeaks<'a, crate::Initialized> {
    type Output = SuperFluxPeaks<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SuperFluxPeaks")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SuperFluxPeaksResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SuperFluxPeaksResult<'algorithm, 'result> {
    /// Get the `peaks` output from the computation result.
    ///
    /// # Description
    ///
    /// detected peaks' instants [s]
    pub fn peaks(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("peaks")?)
    }
}
