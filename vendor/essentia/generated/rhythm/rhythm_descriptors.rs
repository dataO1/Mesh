/// This algorithm computes rhythm features (bpm, beat positions, beat histogram
/// peaks) for an audio signal. It combines RhythmExtractor2013 for beat tracking
/// and BPM estimation with BpmHistogramDescriptors algorithms.
#[allow(dead_code)]
pub struct RhythmDescriptors<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> RhythmDescriptors<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        RhythmDescriptors<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(RhythmDescriptors {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> RhythmDescriptors<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the audio input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<RhythmDescriptorsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(RhythmDescriptorsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for RhythmDescriptors<'a, crate::Initialized> {
    type Output = RhythmDescriptors<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("RhythmDescriptors")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct RhythmDescriptorsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> RhythmDescriptorsResult<'algorithm, 'result> {
    /// Get the `beats_position` output from the computation result.
    ///
    /// # Description
    ///
    /// See RhythmExtractor2013 algorithm documentation
    pub fn beats_position(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("beats_position")?)
    }
    /// Get the `bpm` output from the computation result.
    ///
    /// # Description
    ///
    /// See RhythmExtractor2013 algorithm documentation
    pub fn bpm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpm")?)
    }
    /// Get the `first_peak_weight` output from the computation result.
    ///
    /// # Description
    ///
    /// See BpmHistogramDescriptors algorithm documentation
    pub fn first_peak_weight(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("first_peak_weight")?)
    }
    /// Get the `second_peak_bpm` output from the computation result.
    ///
    /// # Description
    ///
    /// See BpmHistogramDescriptors algorithm documentation
    pub fn second_peak_bpm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("second_peak_bpm")?)
    }
    /// Get the `histogram` output from the computation result.
    ///
    /// # Description
    ///
    /// bpm histogram [bpm]
    pub fn histogram(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("histogram")?)
    }
    /// Get the `confidence` output from the computation result.
    ///
    /// # Description
    ///
    /// See RhythmExtractor2013 algorithm documentation
    pub fn confidence(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("confidence")?)
    }
    /// Get the `bpm_estimates` output from the computation result.
    ///
    /// # Description
    ///
    /// See RhythmExtractor2013 algorithm documentation
    pub fn bpm_estimates(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpm_estimates")?)
    }
    /// Get the `bpm_intervals` output from the computation result.
    ///
    /// # Description
    ///
    /// See RhythmExtractor2013 algorithm documentation
    pub fn bpm_intervals(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpm_intervals")?)
    }
    /// Get the `first_peak_bpm` output from the computation result.
    ///
    /// # Description
    ///
    /// See BpmHistogramDescriptors algorithm documentation
    pub fn first_peak_bpm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("first_peak_bpm")?)
    }
    /// Get the `second_peak_spread` output from the computation result.
    ///
    /// # Description
    ///
    /// See BpmHistogramDescriptors algorithm documentation
    pub fn second_peak_spread(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("second_peak_spread")?)
    }
    /// Get the `first_peak_spread` output from the computation result.
    ///
    /// # Description
    ///
    /// See BpmHistogramDescriptors algorithm documentation
    pub fn first_peak_spread(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("first_peak_spread")?)
    }
    /// Get the `second_peak_weight` output from the computation result.
    ///
    /// # Description
    ///
    /// See BpmHistogramDescriptors algorithm documentation
    pub fn second_peak_weight(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("second_peak_weight")?)
    }
}
