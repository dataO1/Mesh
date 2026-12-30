/// This algorithm deserializes a file formatted in YAML to a Pool. This file can
/// be serialized back into a YAML file using the YamlOutput algorithm. See the
/// documentation for YamlOutput for more information on the specification of the
/// YAML file.
///
/// Note: If an empty sequence is encountered (i.e. "[]"), this algorithm will
/// assume it was intended to be a sequence of Reals and will add it to the output
/// pool accordingly. This only applies to sequences which contain empty sequences.
/// Empty sequences (which are not subsequences) are not possible in a Pool and
/// therefore will be ignored if encountered (i.e. foo: [] (ignored), but foo: [[]]
/// (added as a vector of one empty vector of reals).
#[allow(dead_code)]
pub struct YamlInput<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> YamlInput<'a, crate::Initialized> {
    /// Sets the `format` parameter.
    ///
    /// whether to the input file is in JSON or YAML format
    pub fn format(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("format", value)?;
        Ok(self)
    }
    /// Sets the `filename` parameter.
    ///
    /// Input filename
    pub fn filename(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("filename", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<YamlInput<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(YamlInput {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> YamlInput<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    pub fn compute(
        &mut self,
    ) -> Result<YamlInputResult<'a, '_>, crate::algorithm::ComputeError> {
        Ok(YamlInputResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for YamlInput<'a, crate::Initialized> {
    type Output = YamlInput<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("YamlInput")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct YamlInputResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> YamlInputResult<'algorithm, 'result> {
    /// Get the `pool` output from the computation result.
    ///
    /// # Description
    ///
    /// Pool of deserialized values
    pub fn pool(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Pool>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pool")?)
    }
}
