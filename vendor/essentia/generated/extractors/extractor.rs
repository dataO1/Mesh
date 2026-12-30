/// This algorithm extracts all low-level, mid-level and high-level features from an
/// audio signal and stores them in a pool.
#[allow(dead_code)]
pub struct Extractor<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Extractor<'a, crate::Initialized> {
    /// Sets the `rhythm` parameter.
    ///
    /// compute rhythm features
    pub fn rhythm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("rhythm", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the audio sampling rate
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `tonalHopSize` parameter.
    ///
    /// the hop size for low level tonal features
    pub fn tonal_hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tonalHopSize", value)?;
        Ok(self)
    }
    /// Sets the `lowLevelFrameSize` parameter.
    ///
    /// the frame size for computing low level features
    pub fn low_level_frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowLevelFrameSize", value)?;
        Ok(self)
    }
    /// Sets the `namespace` parameter.
    ///
    /// the main namespace under which to store the results
    pub fn namespace(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("namespace", value)?;
        Ok(self)
    }
    /// Sets the `highLevel` parameter.
    ///
    /// compute high level features
    pub fn high_level(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("highLevel", value)?;
        Ok(self)
    }
    /// Sets the `relativeIoi` parameter.
    ///
    /// compute relative inter onset intervals
    pub fn relative_ioi(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("relativeIoi", value)?;
        Ok(self)
    }
    /// Sets the `dynamicsFrameSize` parameter.
    ///
    /// the frame size for level dynamics
    pub fn dynamics_frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("dynamicsFrameSize", value)?;
        Ok(self)
    }
    /// Sets the `tonalFrameSize` parameter.
    ///
    /// the frame size for low level tonal features
    pub fn tonal_frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tonalFrameSize", value)?;
        Ok(self)
    }
    /// Sets the `tuning` parameter.
    ///
    /// compute tuning frequency
    pub fn tuning(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tuning", value)?;
        Ok(self)
    }
    /// Sets the `dynamics` parameter.
    ///
    /// compute dynamics' features
    pub fn dynamics(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("dynamics", value)?;
        Ok(self)
    }
    /// Sets the `lowLevelHopSize` parameter.
    ///
    /// the hop size for computing low level features
    pub fn low_level_hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowLevelHopSize", value)?;
        Ok(self)
    }
    /// Sets the `dynamicsHopSize` parameter.
    ///
    /// the hop size for level dynamics
    pub fn dynamics_hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("dynamicsHopSize", value)?;
        Ok(self)
    }
    /// Sets the `lowLevel` parameter.
    ///
    /// compute low level features
    pub fn low_level(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowLevel", value)?;
        Ok(self)
    }
    /// Sets the `midLevel` parameter.
    ///
    /// compute mid level features
    pub fn mid_level(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("midLevel", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Extractor<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Extractor {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Extractor<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `audio`: the input audio signal
    pub fn compute(
        &mut self,
        audio: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ExtractorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("audio", audio)?;
        Ok(ExtractorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Extractor<'a, crate::Initialized> {
    type Output = Extractor<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Extractor")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ExtractorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ExtractorResult<'algorithm, 'result> {
    /// Get the `pool` output from the computation result.
    ///
    /// # Description
    ///
    /// the pool where to store the results
    pub fn pool(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Pool>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pool")?)
    }
}
