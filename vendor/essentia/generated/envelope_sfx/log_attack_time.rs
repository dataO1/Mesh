/// This algorithm computes the log (base 10) of the attack time of a signal
/// envelope. The attack time is defined as the time duration from when the sound
/// becomes perceptually audible to when it reaches its maximum intensity. By
/// default, the start of the attack is estimated as the point where the signal
/// envelope reaches 20% of its maximum value in order to account for possible noise
/// presence. Also by default, the end of the attack is estimated as as the point
/// where the signal envelope has reached 90% of its maximum value, in order to
/// account for the possibility that the max value occurres after the logAttack, as
/// in trumpet sounds.
///
/// With this said, LogAttackTime's input is intended to be fed by the output of the
/// Envelope algorithm. In streaming mode, the RealAccumulator algorithm should be
/// connected between Envelope and LogAttackTime.
///
/// Note that startAttackThreshold cannot be greater than stopAttackThreshold and
/// the input signal should not be empty. In any of these cases an exception will
/// be thrown.
#[allow(dead_code)]
pub struct LogAttackTime<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> LogAttackTime<'a, crate::Initialized> {
    /// Sets the `stopAttackThreshold` parameter.
    ///
    /// the percentage of the input signal envelope at which the ending point of the
    /// attack is considered
    pub fn stop_attack_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("stopAttackThreshold", value)?;
        Ok(self)
    }
    /// Sets the `startAttackThreshold` parameter.
    ///
    /// the percentage of the input signal envelope at which the starting point of the
    /// attack is considered
    pub fn start_attack_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("startAttackThreshold", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the audio sampling rate [Hz]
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
    ) -> Result<
        LogAttackTime<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(LogAttackTime {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> LogAttackTime<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal envelope (must be non-empty)
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<LogAttackTimeResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(LogAttackTimeResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for LogAttackTime<'a, crate::Initialized> {
    type Output = LogAttackTime<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("LogAttackTime")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LogAttackTimeResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LogAttackTimeResult<'algorithm, 'result> {
    /// Get the `attackStop` output from the computation result.
    ///
    /// # Description
    ///
    /// the attack end time [s]
    pub fn attack_stop(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("attackStop")?)
    }
    /// Get the `attackStart` output from the computation result.
    ///
    /// # Description
    ///
    /// the attack start time [s]
    pub fn attack_start(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("attackStart")?)
    }
    /// Get the `logAttackTime` output from the computation result.
    ///
    /// # Description
    ///
    /// the log (base 10) of the attack time [log10(s)]
    pub fn log_attack_time(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("logAttackTime")?)
    }
}
