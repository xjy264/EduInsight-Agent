package com.eduinsight.dto;

import jakarta.validation.Valid;
import jakarta.validation.constraints.NotEmpty;
import lombok.Data;

import java.util.ArrayList;
import java.util.List;

@Data
public class ScoreUpsertRequest {
    @Valid
    @NotEmpty(message = "逐题得分不能为空")
    private List<ScoreItemRequest> scores = new ArrayList<>();
}
