/// This algorithm computes beats per minute histogram and its statistics for the
/// highest and second highest peak.
/// Note: histogram vector contains occurance frequency for each bpm value, 0-th
/// element corresponds to 0 bpm value.
#[allow(dead_code)]
pub struct BpmHistogramDescriptors<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> BpmHistogramDescriptors<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        BpmHistogramDescriptors<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(BpmHistogramDescriptors {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> BpmHistogramDescriptors<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `bpm_intervals`: the list of bpm intervals [s]
    pub fn compute(
        &mut self,
        bpm_intervals: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
    ) -> Result<BpmHistogramDescriptorsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("bpm_intervals", bpm_intervals)?;
        Ok(BpmHistogramDescriptorsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for BpmHistogramDescriptors<'a, crate::Initialized> {
    type Output = BpmHistogramDescriptors<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BpmHistogramDescriptors")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BpmHistogramDescriptorsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BpmHistogramDescriptorsResult<'algorithm, 'result> {
    /// Get the `firstPeakSpread` output from the computation result.
    ///
    /// # Description
    ///
    /// spread of the highest peak
    pub fn first_peak_spread(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("firstPeakSpread")?)
    }
    /// Get the `secondPeakBPM` output from the computation result.
    ///
    /// # Description
    ///
    /// value for the second highest peak [bpm]
    pub fn second_peak_bpm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("secondPeakBPM")?)
    }
    /// Get the `firstPeakBPM` output from the computation result.
    ///
    /// # Description
    ///
    /// value for the highest peak [bpm]
    pub fn first_peak_bpm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("firstPeakBPM")?)
    }
    /// Get the `firstPeakWeight` output from the computation result.
    ///
    /// # Description
    ///
    /// weight of the highest peak
    pub fn first_peak_weight(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("firstPeakWeight")?)
    }
    /// Get the `secondPeakWeight` output from the computation result.
    ///
    /// # Description
    ///
    /// weight of the second highest peak
    pub fn second_peak_weight(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("secondPeakWeight")?)
    }
    /// Get the `secondPeakSpread` output from the computation result.
    ///
    /// # Description
    ///
    /// spread of the second highest peak
    pub fn second_peak_spread(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("secondPeakSpread")?)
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
}
