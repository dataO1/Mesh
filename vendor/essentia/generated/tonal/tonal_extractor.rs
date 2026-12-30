/// This algorithm computes tonal features for an audio signal
#[allow(dead_code)]
pub struct TonalExtractor<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TonalExtractor<'a, crate::Initialized> {
    /// Sets the `frameSize` parameter.
    ///
    /// the framesize for computing tonal features
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// the hopsize for computing tonal features
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `tuningFrequency` parameter.
    ///
    /// the tuning frequency of the input signal
    pub fn tuning_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tuningFrequency", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TonalExtractor<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TonalExtractor {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TonalExtractor<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the audio input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TonalExtractorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(TonalExtractorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TonalExtractor<'a, crate::Initialized> {
    type Output = TonalExtractor<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TonalExtractor")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TonalExtractorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TonalExtractorResult<'algorithm, 'result> {
    /// Get the `key_key` output from the computation result.
    ///
    /// # Description
    ///
    /// See Key algorithm documentation
    pub fn key_key(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("key_key")?)
    }
    /// Get the `key_strength` output from the computation result.
    ///
    /// # Description
    ///
    /// See Key algorithm documentation
    pub fn key_strength(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("key_strength")?)
    }
    /// Get the `chords_scale` output from the computation result.
    ///
    /// # Description
    ///
    /// See ChordsDetection algorithm documentation
    pub fn chords_scale(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chords_scale")?)
    }
    /// Get the `chords_changes_rate` output from the computation result.
    ///
    /// # Description
    ///
    /// See ChordsDescriptors algorithm documentation
    pub fn chords_changes_rate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chords_changes_rate")?)
    }
    /// Get the `chords_strength` output from the computation result.
    ///
    /// # Description
    ///
    /// See ChordsDetection algorithm documentation
    pub fn chords_strength(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chords_strength")?)
    }
    /// Get the `key_scale` output from the computation result.
    ///
    /// # Description
    ///
    /// See Key algorithm documentation
    pub fn key_scale(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("key_scale")?)
    }
    /// Get the `chords_histogram` output from the computation result.
    ///
    /// # Description
    ///
    /// See ChordsDescriptors algorithm documentation
    pub fn chords_histogram(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chords_histogram")?)
    }
    /// Get the `hpcp_highres` output from the computation result.
    ///
    /// # Description
    ///
    /// See HPCP algorithm documentation
    pub fn hpcp_highres(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("hpcp_highres")?)
    }
    /// Get the `chords_key` output from the computation result.
    ///
    /// # Description
    ///
    /// See ChordsDescriptors algorithm documentation
    pub fn chords_key(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chords_key")?)
    }
    /// Get the `chords_progression` output from the computation result.
    ///
    /// # Description
    ///
    /// See ChordsDetection algorithm documentation
    pub fn chords_progression(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorString>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chords_progression")?)
    }
    /// Get the `chords_number_rate` output from the computation result.
    ///
    /// # Description
    ///
    /// See ChordsDescriptors algorithm documentation
    pub fn chords_number_rate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chords_number_rate")?)
    }
    /// Get the `hpcp` output from the computation result.
    ///
    /// # Description
    ///
    /// See HPCP algorithm documentation
    pub fn hpcp(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("hpcp")?)
    }
}
