/// This algorithm computes the dynamic complexity defined as the average absolute
/// deviation from the global loudness level estimate on the dB scale. It is related
/// to the dynamic range and to the amount of fluctuation in loudness present in a
/// recording. Silence at the beginning and at the end of a track are ignored in the
/// computation in order not to deteriorate the results.
///
/// References:
///   [1] S. Streich, Music complexity: a multi-faceted description of audio
///   content, UPF, Barcelona, Spain, 2007.
#[allow(dead_code)]
pub struct DynamicComplexity<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> DynamicComplexity<'a, crate::Initialized> {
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
    /// the frame size [s]
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        DynamicComplexity<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(DynamicComplexity {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> DynamicComplexity<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<DynamicComplexityResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(DynamicComplexityResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for DynamicComplexity<'a, crate::Initialized> {
    type Output = DynamicComplexity<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("DynamicComplexity")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct DynamicComplexityResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> DynamicComplexityResult<'algorithm, 'result> {
    /// Get the `dynamicComplexity` output from the computation result.
    ///
    /// # Description
    ///
    /// the dynamic complexity coefficient
    pub fn dynamic_complexity(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("dynamicComplexity")?)
    }
    /// Get the `loudness` output from the computation result.
    ///
    /// # Description
    ///
    /// an estimate of the loudness [dB]
    pub fn loudness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("loudness")?)
    }
}
