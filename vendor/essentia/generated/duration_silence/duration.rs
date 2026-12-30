/// This algorithm outputs the total duration of an audio signal.
#[allow(dead_code)]
pub struct Duration<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Duration<'a, crate::Initialized> {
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
    ) -> Result<Duration<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Duration {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Duration<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<DurationResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(DurationResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Duration<'a, crate::Initialized> {
    type Output = Duration<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Duration")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct DurationResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> DurationResult<'algorithm, 'result> {
    /// Get the `duration` output from the computation result.
    ///
    /// # Description
    ///
    /// the duration of the signal [s]
    pub fn duration(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("duration")?)
    }
}
