/// This algorithm detects if a stereo track has duplicated channels (false
/// stereo).It is based on the Pearson linear correlation coefficient and thus it is
/// robust scaling and shifting between channels.
#[allow(dead_code)]
pub struct FalseStereoDetector<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> FalseStereoDetector<'a, crate::Initialized> {
    /// Sets the `correlationThreshold` parameter.
    ///
    /// threshold to activate the isFalseStereo flag
    pub fn correlation_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("correlationThreshold", value)?;
        Ok(self)
    }
    /// Sets the `silenceThreshold` parameter.
    ///
    /// Silent frames will be skkiped.
    pub fn silence_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("silenceThreshold", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        FalseStereoDetector<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(FalseStereoDetector {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> FalseStereoDetector<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame (must be non-empty)
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorStereoSample>,
    ) -> Result<FalseStereoDetectorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(FalseStereoDetectorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for FalseStereoDetector<'a, crate::Initialized> {
    type Output = FalseStereoDetector<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("FalseStereoDetector")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FalseStereoDetectorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FalseStereoDetectorResult<'algorithm, 'result> {
    /// Get the `isFalseStereo` output from the computation result.
    ///
    /// # Description
    ///
    /// a flag indicating if the frame channes are simmilar
    pub fn is_false_stereo(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("isFalseStereo")?)
    }
    /// Get the `correlation` output from the computation result.
    ///
    /// # Description
    ///
    /// correlation betweeen the input channels
    pub fn correlation(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("correlation")?)
    }
}
